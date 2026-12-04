I will inspect the C status-input boundary and the repository rules.
I will add focused exported-API tests or document equivalence for the reported mutant.
I will verify the mutation where tooling permits and run the project gate.
Production code and existing tests will remain unchanged.
The index contains no C API symbols, so direct source inspection was necessary. The mutation changes status 256 from input 0 to -1; it is observable through the exported helper. Starting the baseline mutation run.
