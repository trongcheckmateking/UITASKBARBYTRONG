#include "release.h"
#include <cassert>
#include <string>

int main() {
    release::Package current{}, later{}, other{};
    auto read=[](std::string s,release::Package &p){return release::parse(s.data(),s.size(),p);};
    const std::string sum(64,'b'), prefix="LuuLy-Win11-x64 ";
    assert(read(prefix+"3.6.3 0 -\n",current) && !current.size);
    assert(read(prefix+"3.6.10 15489233 "+sum+"\r\n",later));
    assert(later.version>current.version && later.sha[31]==0xbb && later.size==15489233);
    assert(read(prefix+"3.7.0 1 "+sum,other) && later.version < other.version);
    assert(read(prefix+"3.6.3 1 "+sum,other) && current.version==other.version);
    for (auto bad:{"3.6.03","3.6","3.a.0","-1.2.3","3.6.3.1","3.6.3+debug","3.6.4-rc1","3.6.65536","3..4","3.6.4/../","3.6.4&"})
        assert(!read(prefix+bad+" 1 "+sum,other));
    assert(!read(prefix+"3.6.4 67108865 "+sum,other));
    assert(!read(prefix+"3.6.4 0 "+sum,other));
    assert(!read(prefix+"3.6.4 1 -",other));
    assert(!read(prefix+"3.6.4 1 "+sum+" https://example.org/",other));
    assert(!read(prefix+"3.6.4 1 "+sum+std::string("\0",1),other));
    assert(!read(prefix+"3.6.4 1 "+std::string(64,'g'),other));
    assert(!read("Smooth 3.6.4 1 "+sum,other));
    assert(!read("",other));
    puts("PASS numeric versions, strict feed identity, digest, missing assets and size limits");
}
