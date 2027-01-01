// Read-only check of the public channel on a disposable Windows runner.
// Use the actual UI actions, without launching the newly downloaded program.
#define wWinMain unused_entry
#include "../Source/main.cpp"
#undef wWinMain
#define CHECK(x) do {if(!(x)){printf("FAIL line %d, phase=%d\n",__LINE__,(int)updates::phase);return 1;}}while(0)
static bool finishRequest() {
    if(!updates::thread || WaitForSingleObject(updates::thread,220000)!=WAIT_OBJECT_0) return false;
    DWORD status=0;
    GetExitCodeThread(updates::thread,&status);
    updates::poll();
    printf("Completed task status=%lu\n",status);
    return status==update_files::Ok;
}
int wmain(int argc,wchar_t **argv) {
    CHECK(argc==4 && GetCurrentDirectoryW(MAX_PATH,base));
    CHECK(PathCombineW(ini,base,L"qa.ini"));
    char line[161]={};
    snprintf(line,sizeof(line),"LuuLy-Win11-x64 %ls %ls %ls",argv[1],argv[2],argv[3]);
    release::Package published{};
    CHECK(release::parse(line,strlen(line),published));
    upgrade::state.version=published.version;
    updates::daily();
    CHECK(!updates::thread);
    act(UPDATE_APP);
    CHECK(finishRequest() && !v.updateReady && updates::phase==updates::Phase::Idle);
    CHECK(updates::transfer.pkg.version==published.version);
    printf("PASS production channel via WinHTTP, current version %s\n",published.name);
    --upgrade::state.version; // Simulate a lower build.
    act(UPDATE_APP);
    CHECK(finishRequest() && updates::phase==updates::Phase::Available && v.updateReady);
    auto &item=updates::transfer;
    CHECK(item.pkg.size==published.size && !memcmp(item.pkg.sha,published.sha,32));
    CHECK(!item.file[0]);
    puts("PASS update available without background download");
    act(UPDATE_APP);
    CHECK(finishRequest() && updates::phase==updates::Phase::Ready);
    CHECK(upgrade::versionOf(item.file)==published.version && isfile(item.file));
    puts("PASS public GitHub asset downloaded by the Windows updater, hash verified and staged");
    return 0;
}
