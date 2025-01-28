#include <stdio.h>
#include <stdint.h>

struct LengthPrefixUInt64Array {
    uint64_t len;
    uint64_t items[];
};

void length_prefix_uint64_array_clear(
    struct LengthPrefixUInt64Array * data
) {
    data->len = 0;
}

void length_prefix_uint64_array_push(
    struct LengthPrefixUInt64Array * data,
    uint64_t value
) {
    data->items[ data->len ] = value;
    data->len += 1;
}

int length_prefix_uint64_array_reverse(
    struct LengthPrefixUInt64Array const * restrict src,
    struct LengthPrefixUInt64Array * restrict dst
) {
    dst->len = src->len;
    for(uint64_t i = 0; i < src->len; ++i) {
        dst->items[i] = src->items[src->len - i - 1];
    }
    return 0;
}

void length_prefix_uint64_array_dump(
    struct LengthPrefixUInt64Array const * data
) {
    printf("Len = %d, [", data->len);
    for( uint64_t i = 0; i < data->len; ++i ) {
        printf("%d; ", data->items[i]);
    }
    printf("]\n");
}
