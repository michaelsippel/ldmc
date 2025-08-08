Immediate:
  * Get Benchmarks working

Near-term:
check:
* BUG:  -O3 kills some Morphisms
* BUG: erroneous code generation with Packed struct layout
* check for Lost Variables

* type Aliases / typedefs (load from input file)
  -- platform specializations
  -- shortcuts

* add highest-common-rung to generated morphism names
  (to avoid potential ambiguities)

* bounds:
  -> ℕ ~ UInt64   --->  ℕ ~ UInt8
    - know that value fits into UInt8 ?

  -> <Digit 128> ~ UInt64   -->  <Digit 128> ~ UInt8
     allows the following path:
        <Digit 128> ~ UInt64
     -> <Digit 128> ~ Char ~ Ascii ~ native.UInt8
     -> <Digit 128> ~ native.UInt8

     this will result in 'invalid digits' that are out of the ascii range
     and is not wanted.
     maybe the Morphism from digit to char should not exist for radix 128 (->value bounds on type vars)?
    -fixed by adding explicit <Digit R>~UInt64 -morph-> <Digit R>~UInt8

* type descriptions: signed posints?
  - Include minus sign '-' into the <Digit Radix> type ?
  - or use [<Digit Radix> | Sign] ?
  - or rather  <SignedPosInt Radix Endianness> ~ {
      sign: <Option Sign~Char>;
      digits: <Seq <Digit 10>~Char>
    };
  - ?

* size estimation & memory allocation
* Distributed Path
* Cost Model
* improve debugability of "no morphism path found"

Future:
* double-ended search ?

Far Future:
* data dependence
* allow to define (ladder-typed) functions, not just morphisms
