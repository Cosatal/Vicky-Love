#define FUSE_USE_VERSION 31
#define _FILE_OFFSET_BITS 64
#include <errno.h>
#include <fcntl.h>
#include <fuse3/fuse.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#define NAME "story000.rpf"
#define SIZE 20003033744ULL
#define BASE_SIZE 20022508672ULL
#define MASK (1ULL << 63)
typedef struct {
    uint64_t start, source;
} Entry;
static Entry *map;
static size_t count;
static int files[2];

static int info(const char *path, struct stat *st, struct fuse_file_info *fi) {
    (void)fi;
    memset(st, 0, sizeof(*st));
    st->st_uid = getuid();
    st->st_gid = getgid();
    if (!strcmp(path, "/")) {
        st->st_mode = S_IFDIR | 0555;
        st->st_nlink = 2;
    } else if (!strcmp(path, "/" NAME)) {
        st->st_mode = S_IFREG | 0444;
        st->st_nlink = 1;
        st->st_size = SIZE;
    } else
        return -ENOENT;
    return 0;
}
static int list(const char *p, void *buf, fuse_fill_dir_t fill, off_t off, struct fuse_file_info *fi,
                enum fuse_readdir_flags flags) {
    (void)off;
    (void)fi;
    (void)flags;
    if (strcmp(p, "/"))
        return -ENOENT;
    fill(buf, ".", NULL, 0, 0);
    fill(buf, "..", NULL, 0, 0);
    fill(buf, NAME, NULL, 0, 0);
    return 0;
}
static int open_file(const char *p, struct fuse_file_info *fi) {
    if (strcmp(p, "/" NAME))
        return -ENOENT;
    if ((fi->flags & O_ACCMODE) != O_RDONLY)
        return -EROFS;
    fi->keep_cache = 1;
    return 0;
}
static int read_file(const char *path, char *buf, size_t n, off_t offset, struct fuse_file_info *fi) {
    (void)path;
    (void)fi;
    if (offset < 0)
        return -EINVAL;
    uint64_t pos = offset;
    if (pos >= SIZE)
        return 0;
    if (n > SIZE - pos)
        n = SIZE - pos;
    size_t lo = 0, hi = count - 1, done = 0;
    while (hi - lo > 1) {
        size_t m = (hi + lo) / 2;
        if (map[m].start <= pos)
            lo = m;
        else
            hi = m;
    }
    while (done < n) {
        uint64_t src = map[lo].source;
        size_t len = map[lo + 1].start - pos;
        if (len > n - done)
            len = n - done;
        ssize_t got = pread(files[src >> 63], buf + done, len, (src & ~MASK) + (pos - map[lo].start));
        if (got < 0 && errno == EINTR)
            continue;
        if (got <= 0)
            return -EIO;
        done += got;
        pos += got;
        if (pos == map[lo + 1].start)
            ++lo;
    }
    return (int)done;
}
static const struct fuse_operations ops = {
    .getattr = info, .readdir = list, .open = open_file, .read = read_file};
int main(int argc, char **argv) {
    if (argc != 3) {
        fprintf(stderr, "Usage: %s original.rpf {mountpoint | --stream}\n", argv[0]);
        return 1;
    }
    files[0] = open(argv[1], O_RDONLY);
    files[1] = open("voices.bin", O_RDONLY);
    FILE *index = fopen("index.bin", "rb");
    struct stat st;
    if (files[0] < 0 || files[1] < 0 || !index) {
        perror("Vicki data");
        return 1;
    }
    if (fstat(fileno(index), &st) || st.st_size < 32 || st.st_size > 128 * 1024 * 1024 ||
        st.st_size % sizeof(Entry))
        return 2;
    count = st.st_size / sizeof(Entry);
    map = malloc(st.st_size);
    if (!map || fread(map, sizeof(Entry), count, index) != count)
        return 2;
    fclose(index);
    uint64_t sizes[2];
    for (int i = 0; i < 2; i++) {
        if (fstat(files[i], &st) || !S_ISREG(st.st_mode))
            return 2;
        sizes[i] = st.st_size;
    }
    if (sizes[0] != BASE_SIZE || map[0].start || map[count - 1].start != SIZE)
        return 2;
    for (size_t i = 0; i < count - 1; i++) {
        uint64_t src = map[i].source, at = src & ~MASK, limit = sizes[src >> 63];
        if (map[i + 1].start <= map[i].start || at >= limit || map[i + 1].start - map[i].start > limit - at)
            return 2;
    }
    // Check every byte with the same read callback, even on hosts without mount access.
    if (!strcmp(argv[2], "--stream")) {
        static char buf[1024 * 1024];
        for (off_t off = 0; (uint64_t)off < SIZE;) {
            int n = read_file("/" NAME, buf, sizeof(buf), off, NULL);
            if (n <= 0 || fwrite(buf, 1, n, stdout) != (size_t)n)
                return 3;
            off += n;
        }
        return fflush(stdout) ? 3 : 0;
    }
    char *args[] = {argv[0], "-o", "ro,default_permissions,fsname=vicki", argv[2], NULL};
    return fuse_main(4, args, &ops, NULL);
}
