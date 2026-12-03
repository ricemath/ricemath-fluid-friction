Plan: fix cppcheck arrayIndexOutOfBoundsCond in excel-xll/src/xll.c set_str (text[24] vs STR_CAP).
Rewrote set_str loop (NUL checked first, pointer walk) to kill cppcheck false positive. cppcheck not runnable here; committing.
