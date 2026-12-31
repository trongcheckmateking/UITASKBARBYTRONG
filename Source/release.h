#pragma once
#include <stdint.h>
#include <stdio.h>
#include <string.h>

// LuuLy-Win11-x64 <major.minor.patch> <bytes> <lowercase SHA-256>
// Only numeric versions enter URLs. URLs and commands never come from the feed.
namespace release {
constexpr uint32_t limit = 64u * 1024 * 1024;
struct Package {
    char name[18] = {};
    uint64_t version = 0;
    uint32_t size = 0;
    unsigned char sha[32] = {};
};
inline bool number(const char *&s, uint32_t max, uint32_t &n, char delimiter) {
    const char *first = s;
    n = 0;
    while (*s >= '0' && *s <= '9') {
        n = n * 10 + (*s++ - '0');
        if (n > max) return false;
    }
    if (s == first || (s - first > 1 && *first == '0') || *s != delimiter) return false;
    ++s;
    return true;
}
inline int digit(char c) {
    return c >= '0' && c <= '9' ? c-'0' : c >= 'a' && c <= 'f' ? c-'a'+10 : -1;
}
inline bool parse(const char *raw, size_t length, Package &out) {
    constexpr char prefix[]="LuuLy-Win11-x64 ";
    if (length < sizeof(prefix) || length > 160 || memchr(raw,0,length) ||
        memcmp(raw,prefix,sizeof(prefix)-1)) return false;
    char buf[161]={};
    memcpy(buf, raw, length);
    if (buf[length-1]=='\n') {
        buf[--length]=0;
        if (buf[length-1]=='\r') buf[--length]=0;
    }
    Package p;
    const char *q=buf+sizeof(prefix)-1;
    uint32_t a,b,c;
    if (!number(q,65535,a,'.') || !a || !number(q,65535,b,'.') || !number(q,65535,c,' ') ||
        !number(q,limit,p.size,' ')) return false;
    p.version = (uint64_t(a)<<48) | (uint64_t(b)<<32) | (uint64_t(c)<<16);
    snprintf(p.name,sizeof(p.name),"%u.%u.%u",a,b,c);
    if (p.size == 0) {
        // A build with no public binary can be reported but never downloaded.
        if (strcmp(q,"-")) return false;
    } else {
        if (strlen(q)!=64) return false;
        for (int i=0;i<32;++i) {
            int x=digit(*q++),y=digit(*q++);
            if (x<0 || y<0) return false;
            p.sha[i]=(unsigned char)(x*16+y);
        }
    }
    out=p;
    return true;
}
} // namespace release
