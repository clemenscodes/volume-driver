#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define SECTOR_SIZE 512
#define LABEL_START 512
#define HEADER_OFFSET 32
#define AREA_START 4096
#define AREA_SIZE (1048576 - 4096)
#define DATA_START 1048576
#define TEXT_BOUND 65536
#define INITIAL_CHECKSUM 0xf597a6cfU

static const char label_mark[] = "LABELONE";
static const char label_type[] = "LVM2 001";
static const char area_magic[] = " LVM2 x[5A%r0N*>";

static uint32_t checksum(uint32_t value, const uint8_t *bytes, size_t length)
{
	size_t position;
	int bit;

	for (position = 0; position < length; position++) {
		value ^= bytes[position];
		for (bit = 0; bit < 8; bit++)
			value = (value >> 1) ^ (0xedb88320U & -(value & 1));
	}
	return value;
}

static void put_u32(uint8_t *bytes, uint32_t value)
{
	int position;

	for (position = 0; position < 4; position++)
		bytes[position] = value >> (8 * position);
}

static void put_u64(uint8_t *bytes, uint64_t value)
{
	int position;

	for (position = 0; position < 8; position++)
		bytes[position] = value >> (8 * position);
}

static int write_bytes(FILE *image, uint64_t offset, const uint8_t *bytes,
		       size_t length)
{
	if (fseek(image, (long)offset, SEEK_SET) != 0)
		return -1;
	if (fwrite(bytes, 1, length, image) != length)
		return -1;
	return 0;
}

static void fill_label(uint8_t *label, const char *uuid, uint64_t device_size)
{
	uint8_t *header = label + HEADER_OFFSET;

	memcpy(label, label_mark, 8);
	put_u64(label + 8, LABEL_START / SECTOR_SIZE);
	put_u32(label + 20, HEADER_OFFSET);
	memcpy(label + 24, label_type, 8);
	memcpy(header, uuid, 32);
	put_u64(header + 32, device_size);
	put_u64(header + 40, DATA_START);
	put_u64(header + 72, AREA_START);
	put_u64(header + 80, AREA_SIZE);
	put_u32(label + 16, checksum(INITIAL_CHECKSUM, label + 20,
				     SECTOR_SIZE - 20));
}

static void fill_header(uint8_t *header, uint64_t text_offset,
			const uint8_t *text, size_t text_length)
{
	memcpy(header + 4, area_magic, 16);
	put_u32(header + 20, 1);
	put_u64(header + 24, AREA_START);
	put_u64(header + 32, AREA_SIZE);
	put_u64(header + 40, text_offset);
	put_u64(header + 48, text_length);
	put_u32(header + 56, checksum(INITIAL_CHECKSUM, text, text_length));
	put_u32(header, checksum(INITIAL_CHECKSUM, header + 4,
				 SECTOR_SIZE - 4));
}

int main(int argc, char **argv)
{
	static uint8_t text[TEXT_BOUND];
	uint8_t label[SECTOR_SIZE] = { 0 };
	uint8_t header[SECTOR_SIZE] = { 0 };
	uint64_t partition_start;
	uint64_t text_offset;
	uint64_t first_length;
	size_t text_length;
	FILE *text_file;
	FILE *image;

	if (argc != 7 || strlen(argv[4]) != 32) {
		fprintf(stderr, "error: physical-volume: arguments image start "
				"size uuid text offset\n");
		return 1;
	}
	partition_start = strtoull(argv[2], NULL, 10);
	text_offset = strtoull(argv[6], NULL, 10);
	text_file = fopen(argv[5], "rb");
	if (!text_file) {
		fprintf(stderr, "error: physical-volume: %s unreadable\n",
			argv[5]);
		return 1;
	}
	text_length = fread(text, 1, TEXT_BOUND - 1, text_file);
	fclose(text_file);
	text[text_length] = 0;
	text_length++;
	if (text_offset < SECTOR_SIZE || text_offset >= AREA_SIZE) {
		fprintf(stderr, "error: physical-volume: text offset %s\n",
			argv[6]);
		return 1;
	}
	first_length = AREA_SIZE - text_offset;
	if (first_length > text_length)
		first_length = text_length;
	fill_label(label, argv[4], strtoull(argv[3], NULL, 10));
	fill_header(header, text_offset, text, text_length);
	image = fopen(argv[1], "r+b");
	if (!image) {
		fprintf(stderr, "error: physical-volume: %s unwritable\n",
			argv[1]);
		return 1;
	}
	if (write_bytes(image, partition_start + LABEL_START, label,
			SECTOR_SIZE) ||
	    write_bytes(image, partition_start + AREA_START, header,
			SECTOR_SIZE) ||
	    write_bytes(image, partition_start + AREA_START + text_offset, text,
			first_length) ||
	    write_bytes(image, partition_start + AREA_START + SECTOR_SIZE,
			text + first_length, text_length - first_length)) {
		fprintf(stderr, "error: physical-volume: %s write\n", argv[1]);
		fclose(image);
		return 1;
	}
	if (fclose(image) != 0) {
		fprintf(stderr, "error: physical-volume: %s close\n", argv[1]);
		return 1;
	}
	printf("physical-volume: label and metadata of %zu bytes written\n",
	       text_length);
	return 0;
}
