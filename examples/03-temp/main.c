#include "build/morphisms.h"
#include <assert.h>

typedef struct {
    nativeUInt64 len;
    _ℝ_nativeFloat64_ items[];
} _Seq___LengthPrefix_nativeUInt64____ℝ_nativeFloat64__;

int main() {
    char bufA[4096];
    char bufB[4096];

    LENGTH_PREFIX_ARRAY_TYPE(nativeUInt64, _ℕ_nativeUInt64_) * src = (void*) &bufA;
    PRESCAN_LENGTH_PREFIX_CALL(nativeUInt64, _ℕ_nativeUInt64_, push)( src, 600 );
    PRESCAN_LENGTH_PREFIX_CALL(nativeUInt64, _ℕ_nativeUInt64_, push)( src, 604 );
    PRESCAN_LENGTH_PREFIX_CALL(nativeUInt64, _ℕ_nativeUInt64_, push)( src, 602 );
    PRESCAN_LENGTH_PREFIX_CALL(nativeUInt64, _ℕ_nativeUInt64_, push)( src, 609 );
    PRESCAN_LENGTH_PREFIX_CALL(nativeUInt64, _ℕ_nativeUInt64_, push)( src, 612 );
    PRESCAN_LENGTH_PREFIX_CALL(nativeUInt64, _ℕ_nativeUInt64_, push)( src, 611 );
    PRESCAN_LENGTH_PREFIX_CALL(nativeUInt64, _ℕ_nativeUInt64_, push)( src, 601 );

    marshal_temp( (void*) bufA, (void*) bufB );

    LENGTH_PREFIX_ARRAY_TYPE(nativeUInt64, _ℤ_nativeInt64_) * msg = (void*) &bufB;
    assert( msg->items[0] == 600 );
    assert( msg->items[1] == 4 );
    assert( msg->items[2] == -2 );
    assert( msg->items[3] == 7 );
    assert( msg->items[4] == 3 );

    demarshal_temp( (void*) bufB, (void*) bufA );

    LENGTH_PREFIX_ARRAY_TYPE(nativeUInt64, _ℝ_nativeFloat64_) * dst = (void*) &bufA;
    for( size_t i = 0; i < dst->len; ++i ) {
        printf("--> %f °C\n", dst->items[i]);
    }
}
