all: build/square
.PHONY: build clean

build:
	mkdir -p build

build/morphisms.h: build
	ldmc \
     -m "marshal: \
	        <ℤ_ 0> ~ native.UInt64 \
	    --> <ℤ_ 0> ~ ℕ ~ <PosInt 10 BigEndian> ~ [~<ValueTerminated 0> <Digit 10>~Char~Ascii~<Restricted 0>~native.UInt8 ] \
	" \
     -m "demarshal: \
            ℕ ~ <PosInt 10 BigEndian> ~ [~<ValueTerminated 0> <Digit 10>~Char~Ascii~<Restricted 0>~native.UInt8 ] \
	    --> ℕ ~ <ℤ_ 0> ~ native.UInt64 \
	" \
     -o build/morphisms.h

build/square: build build/morphisms.h
	gcc -Os -I../../morphisms/runtime/include/ -Ibuild main.c -o build/square

clean:
	rm build/ -rf
