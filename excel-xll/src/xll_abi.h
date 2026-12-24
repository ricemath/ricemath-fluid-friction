/* Own minimal declarations of the Excel C API, written from the public reference.
 * They hold interface facts only (type codes, error codes, function numbers, member list).
 * Only 64-bit Windows is built: the layout below is the x64 one. */
#ifndef XLL_ABI_H
#define XLL_ABI_H

#include <stddef.h>
#include <stdint.h>
#include <wchar.h>

typedef wchar_t XCHAR;

/* Documented members of the XLOPER12 value union: array (pointer, 2 x int32 = 16 bytes),
 * mref and bigdata (16 bytes), flow (8-byte union, 2 x int32, 1 byte, padded = 24 bytes).
 * The largest member is flow with 24 bytes, so the union has 24 bytes. xltype follows at
 * offset 24 and the structure is padded to 8-byte alignment: 32 bytes. */
typedef struct xloper12 {
  union {
    double num;
    XCHAR *str;
    int32_t xbool;
    int32_t err;
    int32_t w;
    struct {
      struct xloper12 *lparray;
      int32_t rows;
      int32_t columns;
    } array; /* xltypeMulti: row-major cells */
    uint64_t pad[3];
  } val;
  uint32_t xltype;
} XLOPER12;

_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 has 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "xltype follows the 24-byte union");

enum {
  xltypeNum = 0x0001,
  xltypeStr = 0x0002,
  xltypeMulti = 0x0040,
  xltypeErr = 0x0010,
  xltypeMissing = 0x0080,
  xltypeNil = 0x0100,
  xltypeInt = 0x0800,
  xlbitDLLFree = 0x4000
};
enum { xlerrValue = 15, xlerrNum = 36, xlerrNA = 42 };
/* Special function numbers carry the xlSpecial flag 0x4000: xlFree is 0, xlGetName is 9. */
enum { xlfRegister = 149, xlGetName = 0x4000 | 9, xlFree = 0x4000 };
enum { xlretSuccess = 0 };

#endif
