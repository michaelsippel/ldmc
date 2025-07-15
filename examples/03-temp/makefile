all: build/temp-sensor
.PHONY: build clean

build:
	mkdir -p build

build/morphisms.h: build
	MORPHISM_BASE=morphbase \
	cargo run --release -- \
	-m "marshal_temp: \
            [~<LengthPrefix native.UInt64>\
                  Temperature ~ PT100 ~ Resistance\
                ~ <WheatstoneBridge 3 4700 100 1300>\
                ~ Potential ~ Volts\
                ~ ℝ ~ <QuantizedLinear 0 1 4096> ~ ℕ ~ native.UInt64\
            ]\
\
            --> [~DeltaSeq\
                Temperature ~ PT100 ~ Resistance\
              ~ <WheatstoneBridge 3 4700 100 1300>\
              ~ Potential ~ Volts\
              ~ ℝ ~ <QuantizedLinear 0 1 4096> ~ ℕ\
            ]\
            ~ [~<LengthPrefix native.UInt64> ℤ ~ native.Int64]\
    " \
    -m "demarshal_temp:\
            [~DeltaSeq\
                Temperature ~ PT100 ~ Resistance\
            ~ <WheatstoneBridge 3 4700 100 1300>\
            ~ Potential ~ Volts\
            ~ ℝ ~ <QuantizedLinear 0 1 4096> ~ ℕ\
            ]\
            ~ [~<LengthPrefix native.UInt64> ℤ ~ native.Int64]\
\
            -->  [~<LengthPrefix native.UInt64>\
                 Temperature ~ Celsius ~ ℝ ~ native.Float64\
            ] " \
    -o build/morphisms.h

build/temp-sensor: build build/morphisms.h
	gcc -Os -I../../morphisms/runtime/include/ -Ibuild main.c -lm -o build/temp-sensor

clean:
	rm build/ -rf
