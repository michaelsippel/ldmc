TARGETS=lib/posint.so

all: $(TARGETS)

lib/%.so: src/%.c
	gcc -shared -o $@ -fPIC $<

clean:
	rm $(TARGETS)

.PHONY: all clean
