#include <stdint.h>
#include <morphisms/length-prefix.h>

int morph_digit_as_char_to_uint8(
    //uint64_t const radix,
    uint8_t const * restrict src,
    uint8_t * restrict dst
) {
    if( *src >= '0' && *src <= '9' )
        *dst = *src - '0';
    else if( *src >= 'a' && *src <= 'f')
        *dst = 0xa + *src - 'a';
    else if( *src >= 'A' && *src <= 'F')
        *dst = 0xa + *src - 'A';
    else
        return -1;

    return 0;
}

int morph_digit_as_char_to_uint64(
    //uint64_t const radix,
    uint8_t const * restrict src,
    uint64_t * restrict dst
) {
    return morph_digit_as_char_to_uint8(src, (void*)dst);
}

int morph_digit_as_uint8_to_char(
    //uint64_t const radix,
    uint8_t const * restrict src,
    uint8_t * restrict dst
) {
    if ( *src < 10 )
        *dst = *src + '0';
    else if( *dst < 16 )
        *dst = *src - 0xa + 'a';
    else
        return -1;

    return 0;
}

int morph_digit_as_uint64_to_char(
    //uint64_t const radix,
    uint64_t const * restrict src,
    uint8_t * restrict dst
) {
    return morph_digit_as_uint8_to_char((void*)src, dst);
}

/* switches endianness by reversing the digit sequence
 */
int morph_posint_endianness(
    uint64_t const radix,

    struct LengthPrefixUInt64Array const * restrict src,
    struct LengthPrefixUInt64Array * restrict dst
) {
    return length_prefix_uint64_array_reverse( src, dst );
}

/* morph radix in little endian
 */
int morph_posint_radix_le(
    uint64_t const src_radix,
    uint64_t const dst_radix,

    struct LengthPrefixUInt64Array const * restrict src,
    struct LengthPrefixUInt64Array * restrict dst
) {
    uint64_t value = 0;

    for( uint64_t i = 0; i < src->len; ++i ) {
        value *= src_radix;
        value += src->items[src->len - i - 1];
    }

    length_prefix_uint64_array_clear( dst );

    while( value > 0 ) {
        length_prefix_uint64_array_push( dst, value % dst_radix );
        value /= dst_radix;
    }

    return 0;
}

/* morph radix in little endian
 */
int morph_posint_radix_be(
    uint64_t const src_radix,
    uint64_t const dst_radix,

    struct LengthPrefixUInt64Array const * restrict src,
    struct LengthPrefixUInt64Array * restrict dst
) {
    uint64_t value = 0;

    for( uint64_t i = 0; i < src->len; ++i ) {
        value *= src_radix;
        value += src->items[i];
    }

    uint64_t v = value;
    dst->len = 0;
    while( v ) {
        dst->len++;
        v /= dst_radix;
    }

    uint64_t i = dst->len;
    while( value > 0 ) {
        dst->items[--i] = ( dst, value % dst_radix );
        value /= dst_radix;
    }

    return 0;
}
