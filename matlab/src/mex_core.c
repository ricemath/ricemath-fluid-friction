/* MEX boundary over the C API. Copyright (c) 2026 Kevin J. Rice */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_fluid_friction_uncertain.h"

typedef int32_t (*Call)(const double *, void *);
typedef int32_t (*Propagate)(const double *, const double *, const double *, double *, double *,
                             int32_t *, double *, const char **);
typedef struct {
    const char *name;
    int count;
    const char *arguments[6];
    Call wide;
    Call narrow;
    Propagate measured;
} Binding;
#include "ricemath_fluidfriction_mex_table.h"

static void fail(const char *detail) {
    mexErrMsgIdAndTxt("ricemath:fluidfriction:invalid_input", "%s", detail);
}

static void check_inputs(const Binding *binding, const mxArray *const *inputs) {
    const mxClassID precision = mxGetClassID(inputs[0]);
    const mwSize dimensions = mxGetNumberOfDimensions(inputs[0]);
    const mwSize *shape = mxGetDimensions(inputs[0]);
    for (int j = 0; j < binding->count; ++j) {
        if ((precision != mxDOUBLE_CLASS && precision != mxSINGLE_CLASS) ||
            mxGetClassID(inputs[j]) != precision || mxIsComplex(inputs[j]) ||
            mxIsSparse(inputs[j]) || mxGetNumberOfDimensions(inputs[j]) != dimensions ||
            memcmp(shape, mxGetDimensions(inputs[j]), (size_t)dimensions * sizeof(*shape)) != 0) {
            fail("Expected real, full, equally shaped floating point arrays");
        }
    }
}

static mxArray *error_detail(const Binding *binding, int32_t status, size_t index) {
    const char *fields[] = {"status", "kind_name", "index", "name"};
    const int32_t position = rm_friction_status_input(status);
    const int has_name = position >= 0 && position < binding->count;
    mxArray *detail = mxCreateStructMatrix(1, 1, has_name ? 4 : 3, fields);
    mxSetField(detail, 0, "status", mxCreateDoubleScalar((double)status));
    mxSetField(detail, 0, "kind_name", mxCreateString(rm_friction_status_name(status)));
    mxSetField(detail, 0, "index", mxCreateDoubleScalar((double)index + 1.0));
    if (has_name) {
        mxSetField(detail, 0, "name", mxCreateString(binding->arguments[position]));
    }
    return detail;
}

static int plain_scalar(const mxArray *value) {
    return (mxIsDouble(value) || mxIsSingle(value)) && !mxIsComplex(value) &&
           !mxIsSparse(value) && mxGetNumberOfElements(value) == 1;
}

static int measured_field(const mxArray *measured, const char *field, double *value) {
    const mxArray *item = mxGetField(measured, 0, field);
    if (item == NULL || !mxIsDouble(item) || !plain_scalar(item)) { return 0; }
    *value = mxGetScalar(item);
    return 1;
}

static int has_struct(int count, const mxArray *const *inputs) {
    for (int j = 0; j < count; ++j) {
        if (mxIsStruct(inputs[j])) { return 1; }
    }
    return 0;
}

static void fail_named(const char *name, const char *rule) {
    char text[160];
    (void)snprintf(text, sizeof(text), "%s %s", name, rule);
    fail(text);
}

static void read_measured(const Binding *binding, const mxArray *const *inputs, double *x,
                          double *deviation) {
    for (int j = 0; j < binding->count; ++j) {
        const char *name = binding->arguments[j];
        deviation[j] = 0.0;
        if (!mxIsStruct(inputs[j])) {
            if (!plain_scalar(inputs[j])) {
                fail_named(name, "must be a real scalar when another input is a struct");
            }
            x[j] = mxGetScalar(inputs[j]);
        } else if (mxGetNumberOfElements(inputs[j]) != 1) {
            fail_named(name, "must be one struct, not a struct array");
        } else if (!measured_field(inputs[j], "value", &x[j]) ||
                   !measured_field(inputs[j], "std_dev", &deviation[j])) {
            fail_named(name, "must be a scalar struct with real double fields value and std_dev");
        }
        if (strcmp(name, "method") == 0 &&
            (mxIsStruct(inputs[j]) || !isfinite(x[j]) || x[j] < (double)INT32_MIN ||
             x[j] > (double)INT32_MAX || trunc(x[j]) != x[j])) {
            fail("method must be an int32-valued number");
        }
    }
}

static int method_offset(const Binding *binding) {
    return strcmp(binding->arguments[0], "method") == 0 ? 1 : 0;
}

static const char *position_name(const Binding *binding, int32_t code) {
    const int32_t position = code / 256 - 1 + method_offset(binding);
    return position >= 0 && position < binding->count ? binding->arguments[position] : NULL;
}

static void measured_error(const Binding *binding, int32_t status) {
    char text[160];
    const int32_t kind = status % 256;
    const char *name = position_name(binding, status);
    if (kind == RM_FRICTION_BAD_STD_DEV) {
        (void)snprintf(text, sizeof(text), "invalid input %s: std_dev must be finite and at least 0",
                       name == NULL ? "std_dev" : name);
        mexErrMsgIdAndTxt("ricemath:fluidfriction:invalid_input", "%s", text);
    }
    if (kind == RM_FRICTION_UNAVAILABLE) {
        mexErrMsgIdAndTxt("ricemath:fluidfriction:unavailable", "%s",
                          "unavailable: no output remains near a seam");
    }
    const char *kind_name = rm_friction_status_name(status);
    (void)snprintf(text, sizeof(text), "ricemath:fluidfriction:%s", kind_name);
    char message[160];
    (void)snprintf(message, sizeof(message), "%s%s%s", kind_name, name == NULL ? "" : ": ",
                   name == NULL ? "" : name);
    mexErrMsgIdAndTxt(text, "%s", message);
}

static void measured_note(const Binding *binding, int32_t note, int is_available) {
    const char *name = position_name(binding, note);
    if (!is_available) {
        mexErrMsgIdAndTxt("ricemath:fluidfriction:unavailable", "%s",
                          "unavailable: a seam lies within two standard deviations");
    }
    if (note % 256 == RM_FRICTION_NOTE_NEAR_LIMIT) {
        char text[160];
        (void)snprintf(text, sizeof(text), "near_limit: %s%s is within two standard deviations "
                       "of a limit or corner", name == NULL ? "the call" : "input ",
                       name == NULL ? "" : name);
        mexWarnMsgIdAndTxt("ricemath:fluidfriction:near_limit", "%s", text);
    }
}

static mxArray *measured_result(int count, double value, double deviation, const double *gradient) {
    const char *fields[] = {"value", "std_dev", "gradient", "unavailable"};
    mxArray *result = mxCreateStructMatrix(1, 1, 4, fields);
    mxArray *grad = mxCreateDoubleMatrix(1, (mwSize)count, mxREAL);
    mxSetField(result, 0, "value", mxCreateDoubleScalar(value));
    mxSetField(result, 0, "std_dev", mxCreateDoubleScalar(deviation));
    memcpy(mxGetPr(grad), gradient, (size_t)count * sizeof(double));
    mxSetField(result, 0, "gradient", grad);
    mxSetField(result, 0, "unavailable", mxCreateStructMatrix(1, 1, 0, NULL));
    return result;
}

static void measured(const Binding *binding, mxArray **output, const mxArray *const *inputs) {
    double x[6] = {0};
    double deviation[6] = {0};
    double gradient[6] = {0};
    double value = 0.0;
    double spread = 0.0;
    int32_t note = 0;
    const char *detail = NULL;
    if (binding->measured == NULL) {
        fail("This function has no measured-input form");
        return;
    }
    read_measured(binding, inputs, x, deviation);
    const int32_t status = binding->measured(x, deviation, NULL, &value, &spread, &note, gradient,
                                             &detail);
    if (status != RM_FRICTION_OK) { measured_error(binding, status); }
    measured_note(binding, note, note % 256 != RM_FRICTION_NOTE_UNAVAILABLE);
    *output = measured_result(binding->count - method_offset(binding), value, spread,
                              &gradient[method_offset(binding)]);
}

static void evaluate(const Binding *binding, mxArray **output, mxArray **detail,
                     const mxArray *const *inputs) {
    check_inputs(binding, inputs);
    const mxClassID precision = mxGetClassID(inputs[0]);
    const size_t count = mxGetNumberOfElements(inputs[0]);
    const mwSize dimensions = mxGetNumberOfDimensions(inputs[0]);
    const mwSize *shape = mxGetDimensions(inputs[0]);
    *output = mxCreateNumericArray(dimensions, shape, precision, mxREAL);
    *detail = mxCreateDoubleMatrix(0, 0, mxREAL);
    for (size_t i = 0; i < count; ++i) {
        double arguments[6] = {0};
        for (int j = 0; j < binding->count; ++j) {
            arguments[j] = precision == mxSINGLE_CLASS ?
                (double)((const float *)mxGetData(inputs[j]))[i] :
                ((const double *)mxGetData(inputs[j]))[i];
            if (strcmp(binding->arguments[j], "method") == 0 &&
                (!isfinite(arguments[j]) || arguments[j] < (double)INT32_MIN ||
                 arguments[j] > (double)INT32_MAX || trunc(arguments[j]) != arguments[j])) {
                fail("method must be an int32-valued number");
            }
        }
        const int32_t status = precision == mxSINGLE_CLASS ?
            binding->narrow(arguments, &((float *)mxGetData(*output))[i]) :
            binding->wide(arguments, &((double *)mxGetData(*output))[i]);
        if (status != RM_FRICTION_OK) {
            mxDestroyArray(*output);
            mxDestroyArray(*detail);
            *output = mxCreateDoubleMatrix(0, 0, mxREAL);
            *detail = error_detail(binding, status, i);
            return;
        }
    }
}

static int valid_name(int nlhs, int nrhs, const mxArray *prhs[], char *name, size_t size) {
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1) { return 0; }
    if (mxGetNumberOfDimensions(prhs[0]) != 2) { return 0; }
    if (mxGetString(prhs[0], name, (mwSize)size) != 0) { return 0; }
    return strlen(name) == mxGetNumberOfElements(prhs[0]);
}

static int builtin(const char *name, int nrhs, const mxArray *prhs[], mxArray *plhs[]) {
    if (strcmp(name, "method_name") == 0) {
        if (nrhs != 2 || mxGetNumberOfElements(prhs[1]) != 1 ||
            !(mxIsDouble(prhs[1]) || mxIsSingle(prhs[1])) ||
            mxIsComplex(prhs[1]) || mxIsSparse(prhs[1])) {
            fail("method must be one real float scalar");
        }
        const double method = mxGetScalar(prhs[1]);
        if (!isfinite(method) || method < 0.0 ||
            method >= (double)rm_friction_method_count() || method != floor(method)) {
            fail("unknown method");
        }
        plhs[0] = mxCreateString(rm_friction_method_name((int32_t)method));
        return 1;
    }
    if (nrhs != 1) { return 0; }
    if (strcmp(name, "method_count") == 0) {
        plhs[0] = mxCreateDoubleScalar(rm_friction_method_count());
        return 1;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_friction_version());
        return 1;
    }
    if (strcmp(name, "laminar_transition_pipe") == 0) {
        plhs[0] = mxCreateDoubleScalar(rm_friction_laminar_transition_pipe());
        return 1;
    }
    if (strcmp(name, "functions") == 0) {
        mwSize count = (mwSize)(sizeof(bindings) / sizeof(bindings[0]));
        plhs[0] = mxCreateCellMatrix(1, count);
        for (mwIndex i = 0; i < count; ++i) {
            mxSetCell(plhs[0], i, mxCreateString(bindings[i].name));
        }
        return 1;
    }
    return 0;
}

static void finish_detail(mxArray *detail, int nlhs, mxArray *plhs[]) {
    if (nlhs == 2) {
        plhs[1] = detail;
        return;
    }
    if (mxIsEmpty(detail)) {
        mxDestroyArray(detail);
        return;
    }
    char kind[48];
    char identifier[96];
    (void)mxGetString(mxGetField(detail, 0, "kind_name"), kind, sizeof(kind));
    (void)snprintf(identifier, sizeof(identifier), "ricemath:fluidfriction:%s", kind);
    mxDestroyArray(detail);
    mexErrMsgIdAndTxt(identifier, "%s", kind);
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    if (!valid_name(nlhs, nrhs, prhs, name, sizeof(name))) {
        fail("Expected a function name and at most two outputs");
    }
    if (builtin(name, nrhs, prhs, plhs)) {
        if (nlhs == 2) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
        return;
    }
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) != 0) { continue; }
        if (nrhs != bindings[i].count + 1) { fail("Incorrect input count"); }
        mxArray *detail = NULL;
        if (has_struct(bindings[i].count, &prhs[1])) {
            measured(&bindings[i], &plhs[0], &prhs[1]);
            if (nlhs == 2) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
            return;
        }
        evaluate(&bindings[i], &plhs[0], &detail, &prhs[1]);
        finish_detail(detail, nlhs, plhs);
        return;
    }
    fail("Unknown function name");
}
