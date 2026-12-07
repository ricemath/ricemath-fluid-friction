Will inspect the independent verification generator and the reported Pyright failure.
Will keep changes within the assigned verification paths and preserve generated fixture provenance.
Will run focused verification and the declared project gate before finishing.
Reproduced the reported Pyright failure; corrected upstream-reference annotations to ModuleType | None, matching the dynamically imported optional module.
