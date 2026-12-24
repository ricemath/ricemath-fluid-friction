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

static int builtin(const char *name, int nrhs, mxArray *plhs[]) {
    if (nrhs != 1) { return 0; }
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
    if (builtin(name, nrhs, plhs)) { return; }
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) != 0) { continue; }
        if (nrhs != bindings[i].count + 1) { fail("Incorrect input count"); }
        mxArray *detail = NULL;
        evaluate(&bindings[i], &plhs[0], &detail, &prhs[1]);
        finish_detail(detail, nlhs, plhs);
        return;
    }
    fail("Unknown function name");
}
