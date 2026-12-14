// SPDX-License-Identifier: MPL-2.0
#define _GNU_SOURCE
#include <assert.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#define PAGE 4096
#define N 512
static unsigned char data[N*PAGE+777], buf[sizeof(data)];
int main(int argc, char **argv) {
    assert(argc==3);
    int mode=atoi(argv[1]);
    int fd=open(argv[2],mode==2 ? O_RDONLY : O_CREAT|O_RDWR,0600);
    assert(fd>=0);
    for(int i=0;i<N;i+=2) {
        memset(data+i*PAGE,0x6a,PAGE);
        if(!mode) assert(pwrite(fd,data+i*PAGE,PAGE,i*PAGE)==PAGE);
    }
    if(!mode) {assert(!fsync(fd)); return close(fd);}
    for(int round=1;round<=9;round++) {
        size_t first=round==1 ? 0 : 13;
        size_t last=round==1 ? sizeof(data) : PAGE*128-11;
        memset(data+first,round,last-first);
        if(mode==1) {
            for(size_t off=first;off<last;) {
                size_t n=last-off < PAGE ? last-off : PAGE;
                assert(pwrite(fd,data+off,n,off)==n);
                off+=n;
            }
            usleep(20000);
            assert(pread(fd,buf,sizeof(buf),0)==sizeof(buf));
            assert(!memcmp(buf,data,sizeof(data)));
        }
    }
    if(mode==1) assert(!fsync(fd));
    assert(pread(fd,buf,sizeof(buf),0)==sizeof(buf));
    assert(!memcmp(buf,data,sizeof(data)));
    assert(lseek(fd,0,SEEK_END)==sizeof(buf));
    assert(!close(fd));
    printf("CHECK_PASS mode=%d bytes=%zu\n",mode,sizeof(buf));
}
