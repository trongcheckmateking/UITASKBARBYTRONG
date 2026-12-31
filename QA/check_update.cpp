// Standalone QA tool, compiled only in the workflow, never run by the app.
#define wWinMain unused_entry
#include "../Source/main.cpp"
#undef wWinMain
#define CHECK(x) do {if(!(x)){printf("FAIL line %d\n",__LINE__);return 1;}}while(0)
static DWORD WINAPI finished(void *) {return update_files::Ok;}
static void reply(updates::Phase requestedPhase) {
    updates::phase=requestedPhase;
    updates::thread=CreateThread(nullptr,0,finished,nullptr,0,nullptr);
    WaitForSingleObject(updates::thread,5000);
    updates::poll();
}
int wmain(int argc,wchar_t **argv) {
    using namespace update_files;
    CHECK(argc==4);
    wchar_t host[96]={},path[8192]={},url[]=L"https://release-assets.githubusercontent.com/a?b=c",
            fake[]=L"https://release-assets.githubusercontent.com.evil.invalid/a",
            bad[]=L"http://objects.githubusercontent.com/a";
    CHECK(redirect(url,host,path) && !wcscmp(path,L"/a?b=c"));
    CHECK(!redirect(fake,host,path) && !redirect(bad,host,path));
    puts("PASS HTTPS release redirect validation");
    wchar_t folder[MAX_PATH]={},zip[MAX_PATH]={},file[MAX_PATH]={};
    CHECK(GetCurrentDirectoryW(MAX_PATH,folder));
    CHECK(PathCombineW(zip,folder,L"package.zip"));
    char line[161]={};
    snprintf(line,sizeof(line),"LuuLy-Win11-x64 %ls %ls %ls",argv[1],argv[2],argv[3]);
    auto &pkg=updates::transfer.pkg;
    CHECK(release::parse(line,strlen(line),pkg));
    upgrade::state.version=pkg.version;
    reply(updates::Phase::Checking);
    CHECK(updates::phase==updates::Phase::Idle && !v.updateReady);
    upgrade::state.version++;
    reply(updates::Phase::Checking);
    CHECK(updates::phase==updates::Phase::Idle && !v.updateReady);
    upgrade::state.version-=2;
    reply(updates::Phase::Checking);
    CHECK(updates::phase==updates::Phase::Available && v.updateReady);
    puts("PASS same, older and newer release states");
    pkg.sha[2]^=1;
    CHECK(unpack(folder,zip,pkg,file)==Invalid && !isfile(L"LuuLy\\LuuLy.exe"));
    pkg.sha[2]^=1;
    pkg.size--;
    CHECK(unpack(folder,zip,pkg,file)==Invalid && !isfile(L"LuuLy\\LuuLy.exe"));
    pkg.size++;
    CHECK(unpack(folder,zip,pkg,file)==update_files::Ok && isfile(file));
    reply(updates::Phase::Downloading);
    CHECK(updates::phase==updates::Phase::Ready && v.updateReady);
    puts("PASS invalid SHA and length refused, real ZIP extracted, product version verified and ready");
    return 0;
}
