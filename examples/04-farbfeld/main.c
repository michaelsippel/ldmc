#include <stdint.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#include <morphisms.h>

char * size = "\
    size ImageSize = Λwidth:ℕ ↦ Λheight:ℕ ↦ (width * height);\
";

typedef float f32x4 __attribute__ ((vector_size (16)));

struct ColorRGBAu16 { uint16_t red; uint16_t green; uint16_t blue; uint16_t alpha; };
struct ColorHSVAf32 { float hue; float saturation; float value; float alpha; };
struct Image_SoA_HSV_f32x4 {
    uint64_t size;
    f32x4 * hue;
    f32x4 * saturation;
    f32x4 * value;
    f32x4 * alpha;
};

uint64_t div_by_four(uint64_t x) {
    return (x/4) + (x&0b11);
}

void filter_saturate(struct Image_SoA_HSV_f32x4 * image, float saturation_factor) {
    uint64_t vector_size = div_by_four(image->size);
    for( size_t i = 0; i < vector_size; ++i) {
        image->saturation[i] = image->saturation[i] * saturation_factor;
    }
}

struct Farbfeld {
    uint64_t magic;
    uint32_t width;
    uint32_t height;
    uint16_t data[];
};

struct Farbfeld *read_farbfeld(const char *filename) {
    FILE *f = fopen(filename, "rb");
    if (!f) return NULL;

    char magic_bytes[8];
    if (fread(magic_bytes, 1, 8, f) != 8 || memcmp(magic_bytes, "farbfeld", 8) != 0) {
        fclose(f);
        return NULL;
    }

    uint32_t width, height;
    if (fread(&width, 4, 1, f) != 1 || fread(&height, 4, 1, f) != 1) {
        fclose(f);
        return NULL;
    }

    width = __builtin_bswap32(width);
    height = __builtin_bswap32(height);

    size_t npixels = (size_t)width * height;
    size_t datasize = npixels * 4 * sizeof(uint16_t); // RGBA, 4 channels

    struct Farbfeld *img = malloc(sizeof(struct Farbfeld) + datasize);
    if (!img) {
        fclose(f);
        return NULL;
    }

    img->magic = 0x6661726266656c64ULL; // "farbfeld"
    img->width = width;
    img->height = height;

    if (fread(img->data, 1, datasize, f) != datasize) {
        free(img);
        fclose(f);
        return NULL;
    }

    // Convert from big-endian to host byte order
    for (size_t i = 0; i < npixels * 4; ++i)
        img->data[i] = __builtin_bswap16(img->data[i]);

    fclose(f);
    return img;
}

int write_farbfeld(const char *filename, const struct Farbfeld *img) {
    FILE *f = fopen(filename, "wb");
    if (!f) return -1;

    // Write magic bytes
    if (fwrite("farbfeld", 1, 8, f) != 8) {
        fclose(f);
        return -1;
    }

    // Convert and write width and height as big-endian
    uint32_t w_be = __builtin_bswap32(img->width);
    uint32_t h_be = __builtin_bswap32(img->height);
    if (fwrite(&w_be, 4, 1, f) != 1 || fwrite(&h_be, 4, 1, f) != 1) {
        fclose(f);
        return -1;
    }

    // Convert and write pixel data as big-endian
    size_t npixels = (size_t)img->width * img->height;
    for (size_t i = 0; i < npixels * 4; ++i) {
        uint16_t be_val = __builtin_bswap16(img->data[i]);
        if (fwrite(&be_val, 2, 1, f) != 1) {
            fclose(f);
            return -1;
        }
    }

    fclose(f);
    return 0;
}

int main(int argc, char* argv[]) {
    /* read Farbfeld Format */
    struct Farbfeld * farbfeld;
    if( argc > 1 )
        farbfeld = read_farbfeld(argv[1]);
    else {
        fprintf(stderr, "Error: no input file specified!\n");
        return -1;
    }

    /* morph into SIMD friendly HSVf32 image */
    struct Image_SoA_HSV_f32x4 hsv_image;
    hsv_image.size = farbfeld->width * farbfeld->height;
    uint64_t vector_size = 1 + (hsv_image.size-1)/4 ;
    hsv_image.hue = malloc( vector_size * sizeof(f32x4) );
    hsv_image.saturation = malloc( vector_size * sizeof(f32x4) );
    hsv_image.value = malloc( vector_size * sizeof(f32x4) );
    hsv_image.alpha = malloc( vector_size * sizeof(f32x4) );

    #define VECTOR_SIZE 4

    for(uint64_t i = 0; i < farbfeld->width*farbfeld->height; i += VECTOR_SIZE) {
        struct ColorHSVAf32 hsv[VECTOR_SIZE];
        uint64_t vector_idx = i / VECTOR_SIZE;

        for( unsigned j = 0; j < VECTOR_SIZE; ++j ) {
            if( (i+j) < farbfeld->width*farbfeld->height ) {
                morph_RGBAu16_to_HSVAf32( (void*)&farbfeld->data[4*(i+j)], (void*)&hsv[j] );

                // morph AoS to SoA
                hsv_image.hue[vector_idx][j] = hsv[j].hue;
                hsv_image.saturation[vector_idx][j] = hsv[j].saturation;
                hsv_image.value[vector_idx][j] = hsv[j].value;
                hsv_image.alpha[vector_idx][j] = hsv[j].alpha;
            }
            else break;
        }
    }

    memset(farbfeld->data, 0, farbfeld->width*farbfeld->height*4*2);

    /* apply filter */
    filter_saturate(&hsv_image, 0.1);

    /* morph back to RGBu16 */
    //memset(source_image.data, 0, source_image.size * sizeof(struct ColorRGBAu16));
    for(uint64_t i = 0; i < farbfeld->width*farbfeld->height; ++i) {
        // morph SoA to AoS
        struct ColorHSVAf32 hsv = {
            .hue = hsv_image.hue[i/4][i%4],
            .saturation = hsv_image.saturation[i/4][i%4],
            .value = hsv_image.value[i/4][i%4],
            .alpha = hsv_image.alpha[i/4][i%4],
        };

        // morph Hsv to Rgb
        morph_HSVAf32_to_RGBAu16( (void*)&hsv, (void*)& farbfeld->data[i*4] );
    }

    /* write farbfeld */
    if( argc > 2 ) {
        fprintf(stderr, "write farbfeld to %s\n", argv[2]);
        write_farbfeld(argv[2], farbfeld);
    } else {
        fprintf(stderr, "Error: no output file specified!");
    }

    return 0;
}
