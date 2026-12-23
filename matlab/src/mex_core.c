/* MEX boundary over the C API. Copyright (c) 2026 Kevin J. Rice */
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_fluid_friction.h"

typedef int32_t (*Call)(const double *, void *);
typedef struct {
    const char *name;
    int count;
    const char *arguments[6];
    Call wide;
    Call narrow;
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

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1 ||
        mxGetNumberOfDimensions(prhs[0]) != 2 ||
        mxGetString(prhs[0], name, sizeof(name)) != 0 ||
        strlen(name) != mxGetNumberOfElements(prhs[0])) {
        fail("Expected a function name and at most two outputs");
    }
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_friction_version());
        return;
    }
    if (strcmp(name, "laminar_transition_pipe") == 0 && nrhs == 1) {
        plhs[0] = mxCreateDoubleScalar(rm_friction_laminar_transition_pipe());
        return;
    }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix(1, sizeof(bindings) / sizeof(bindings[0]));
        for (mwIndex i = 0; i < (mwIndex)(sizeof(bindings) / sizeof(bindings[0])); ++i) {
            mxSetCell(plhs[0], i, mxCreateString(bindings[i].name));
        }
        return;
    }
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) == 0) {
            if (nrhs != bindings[i].count + 1) { fail("Incorrect input count"); }
            mxArray *detail = NULL;
            evaluate(&bindings[i], &plhs[0], &detail, &prhs[1]);
            if (nlhs == 2) {
                plhs[1] = detail;
            } else if (!mxIsEmpty(detail)) {
                char kind[48];
                char identifier[96];
                (void)mxGetString(mxGetField(detail, 0, "kind_name"), kind, sizeof(kind));
                (void)snprintf(identifier, sizeof(identifier), "ricemath:fluidfriction:%s", kind);
                mxDestroyArray(detail);
                mexErrMsgIdAndTxt(identifier, "%s", kind);
            } else {
                mxDestroyArray(detail);
            }
            return;
        }
    }
    fail("Unknown function name");
}
