all: build/varint

.PHONY: all clean

build:
	mkdir -p build

build/morphisms.c: build
	MORPHISM_BASE=morphbase cargo run -- -m "\
	        main: ℕ~<PosInt 10 BigEndian> \
					~[~<ValueTerminated 0>  \
					    <Digit 10>~Char~Ascii~native.UInt8 \
					 ] \
			-->  ℕ~<PosInt 128 LittleEndian> \
			    ~[~MsbCont \
						<Digit 128>~<ℤ_ 128>~native.UInt8 \
				 ]" \
	    -o build/morphisms.c
	clang-format -i build/morphisms.c

build/varint: build/morphisms.c
	gcc -g -O1 -lm -Ibuild -I../../morphisms/runtime/include/ build/morphisms.c -o build/varint

clean:
	rm build/* -rf
