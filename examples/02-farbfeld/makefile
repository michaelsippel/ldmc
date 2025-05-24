
all: build/color-filter
.PHONY: all clean

build:
	mkdir -p build

build/morphisms.h: build
	ldmc \
	  -m  "morph_RGBAu16_to_HSVAf32 : \
			RgbaColor ~ RGB ~ { \
				red: ℝ ~ <QuantizedLinear 0 1 65535> ~ ℕ ~ <PosInt 256 BigEndian>~[~<StaticLength 2> <Digit 256>~native.UInt8]; \
				green: ℝ ~ <QuantizedLinear 0 1 65535> ~ ℕ ~ <PosInt 256 BigEndian>~[~<StaticLength 2> <Digit 256>~native.UInt8]; \
				blue: ℝ ~ <QuantizedLinear 0 1 65535> ~ ℕ ~ <PosInt 256 BigEndian>~[~<StaticLength 2> <Digit 256>~native.UInt8]; \
				alpha: ℝ ~ <QuantizedLinear 0 1 65535> ~ ℕ ~ <PosInt 256 BigEndian>~[~<StaticLength 2> <Digit 256>~native.UInt8]; \
			} \
		 --> RgbaColor ~ HSV ~ { \
					hue: Angle ~ Turns ~ ℝ ~ native.Float32; \
					saturation: ℝ ~ native.Float32; \
					value: ℝ ~ native.Float32; \
					alpha: ℝ ~ native.Float32; \
				} \
" \
      -m "morph_HSVAf32_to_RGBAu16 : \
                RgbaColor ~ HSV ~ { \
            	   	hue: Angle~Turns~ℝ~native.Float32; \
                    saturation: ℝ~native.Float32; \
                    value: ℝ~native.Float32; \
                    alpha: ℝ ~ native.Float32; \
                } \
            --> RgbaColor ~ RGB ~ { \
                    red: ℝ~<QuantizedLinear 0 1 65535> ~ ℕ ~ <PosInt 256 BigEndian>~[~<StaticLength 2> <Digit 256>~native.UInt8]; \
                    green: ℝ~<QuantizedLinear 0 1 65535> ~ ℕ ~ <PosInt 256 BigEndian>~[~<StaticLength 2> <Digit 256>~native.UInt8]; \
                    blue: ℝ~<QuantizedLinear 0 1 65535> ~ ℕ ~ <PosInt 256 BigEndian>~[~<StaticLength 2> <Digit 256>~native.UInt8]; \
                    alpha: ℝ~<QuantizedLinear 0 1 65535> ~ ℕ ~ <PosInt 256 BigEndian>~[~<StaticLength 2> <Digit 256>~native.UInt8]; \
                } \
" \
	   -o build/morphisms.h

build/color-filter: build/morphisms.h
	gcc -g -O1 -lm -Ibuild -I../../morphisms/runtime/include/ main.c -o build/colorfilter

clean:
	rm build/ -rf
