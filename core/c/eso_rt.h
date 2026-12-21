/* SPDX-License-Identifier: 0BSD
 *
 * Copyright (C) 2026 seesee010
 *
 * Permission to use, copy, modify, and/or distribute this software for any
 * purpose with or without fee is hereby granted.
 *
 * THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES
 * WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
 * MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY
 * SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER
 * RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT,
 * NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE
 * USE OR PERFORMANCE OF THIS SOFTWARE. */

/* eso_rt.h: the C part of eso. Generated programs include this file.
 *
 * The world is the array m. One cell is one bit and holds 0 or 1.
 * Numbers have the lowest bit first. `at` is always the first cell.
 *
 * Constant cells such as m[12] are not checked here, the generator has to.
 * Everything is `static inline`, so unused parts cause no warnings.
 */
#ifndef ESO_RT_H
#define ESO_RT_H

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

/* Number of cells. To change it, define a plain number before the include. */
#ifndef ESO_CELLS
#define ESO_CELLS 16777216
#endif
#if ESO_CELLS < 1 || ESO_CELLS > 4294967295
#error "ESO_CELLS must be between 1 and 4294967295"
#endif

static unsigned char m[ESO_CELLS];

/* Print "error: what (n)" and exit with 1. Output so far is kept. */
static inline void eso_fail(const char *what, uint32_t n) {
    (void)fflush(stdout);
    (void)fprintf(stderr, "error: %s (%lu)\n", what, (unsigned long)n);
    exit(1);
}

/* The generator has to end every program with this and not with `return`, or
 * lost output goes unnoticed. Until then a write error stops nothing. */
static inline void eso_end(int code) {
    if (ferror(stdout) || fflush(stdout)) eso_fail("can not write", 0);
    exit(code);
}

/* Fail unless the n cells starting at `at` exist. Names the first missing. */
static inline void eso_check(uint32_t at, uint32_t n) {
    const uint32_t cells = (uint32_t)(ESO_CELLS);
    if (at >= cells) eso_fail("address outside of the world", at);
    if (n > cells - at) eso_fail("address outside of the world", cells);
}

/* n cells to a number and back, n <= 32 */
static inline uint32_t eso_get(uint32_t at, uint32_t n) {
    uint32_t v = 0;
    eso_check(at, n);
    for (uint32_t i = 0; i < n; i++) v |= (uint32_t)m[at + i] << i;
    return v;
}

static inline void eso_set(uint32_t at, uint32_t n, uint32_t v) {
    eso_check(at, n);
    for (uint32_t i = 0; i < n; i++) m[at + i] = (unsigned char)(v >> i & 1u);
}

/* The pointer in 32 cells, safe to use as an index: m[addr(40)] */
static inline uint32_t addr(uint32_t at) {
    const uint32_t to = eso_get(at, 32);
    eso_check(to, 1);
    return to;
}

/* The character in 8 cells: putchar(byte(50)) */
static inline int byte(uint32_t at) {
    return (int)eso_get(at, 8);
}

/* Next byte of stdin into 8 cells. The ninth is 1 at the end, else 0. */
static inline void eso_getchar(uint32_t at) {
    int c;
    eso_check(at, 9);
    c = getchar();
    if (c == EOF && ferror(stdin)) eso_fail("can not read a file", 0);
    eso_set(at, 8, c == EOF ? 0u : (uint32_t)c);
    m[at + 8] = c == EOF;
}

/* Bridge for C blocks: <bit> is unsigned, <int> is int32_t. */
static inline unsigned eso_get_bit(uint32_t at) {
    return (unsigned)eso_get(at, 1);
}

/* Any value other than 0 counts as 1. */
static inline void eso_set_bit(uint32_t at, unsigned v) {
    eso_set(at, 1, v != 0);
}

/* A plain cast of a large uint32_t would be implementation-defined. */
static inline int32_t eso_get_int(uint32_t at) {
    const uint32_t v = eso_get(at, 32);
    return v <= 0x7fffffffu ? (int32_t)v : -(int32_t)(0xffffffffu - v) - 1;
}

static inline void eso_set_int(uint32_t at, int32_t v) {
    eso_set(at, 32, (uint32_t)v);
}

#endif
