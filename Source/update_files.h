#pragma once
#include <winhttp.h>
#include "release.h"

// The publisher pins the public ZIP in main. Never accept a URL, file name,
// command or destination directory from an update response.
namespace update_files {
constexpr wchar_t repo[]=L"trongcheckmateking/UITASKBARBYTRONG";
constexpr wchar_t feed[]=L"/trongcheckmateking/UITASKBARBYTRONG/main/updates/win-x64.txt";
enum Result : DWORD { Ok, Offline, Invalid, Unavailable, Disk, Archive, Cancelled };

struct Internet {
    HINTERNET h;
    explicit Internet(HINTERNET handle):h(handle){}
    ~Internet(){ if(h) WinHttpCloseHandle(h); }
    Internet(const Internet&)=delete;
};

inline bool redirect(wchar_t *url, wchar_t (&host)[96], wchar_t (&path)[8192]) {
    if (_wcsnicmp(url,L"https://",8)) return false;
    const wchar_t *server=url+8;
    const wchar_t *slash=wcschr(server,L'/');
    if (!slash || slash-server>=96 || wcslen(slash)>=8192) return false;
    wmemcpy(host,server,slash-server);
    host[slash-server]=0;
    if (_wcsicmp(host,L"release-assets.githubusercontent.com") &&
        _wcsicmp(host,L"objects.githubusercontent.com")) return false;
    wcscpy(path,slash);
    return true;
}

struct Transfer {
    release::Package pkg{};
    volatile LONG cancel=0, percent=0;
    wchar_t file[MAX_PATH]={};
    bool stopped() { return InterlockedCompareExchange(&cancel,0,0)!=0; }
    Result receive(HINTERNET request, HANDLE fileOut) {
        char info[161]={}, chunk[32768];
        DWORD total=0;
        const DWORD maximum=fileOut ? pkg.size : 160;
        const ULONGLONG until=GetTickCount64()+(fileOut?180000:20000);
        for (;;) {
            if (stopped()) return Cancelled;
            if (GetTickCount64()>=until) return Offline;
            DWORD bytes=0;
            if (!WinHttpReadData(request,chunk,sizeof(chunk),&bytes)) return Offline;
            if (!bytes) break;
            if (bytes>maximum-total) return Invalid;
            if (fileOut) {
                DWORD sent=0;
                if (!WriteFile(fileOut,chunk,bytes,&sent,nullptr) || sent!=bytes) return Disk;
                InterlockedExchange(&percent,(LONG)((total+bytes)*100ULL/maximum));
            } else memcpy(info+total,chunk,bytes);
            total+=bytes;
        }
        if (fileOut) return total==maximum ? Ok : Invalid;
        return release::parse(info,total,pkg) ? Ok : Invalid;
    }
    Result fetch(HANDLE output=nullptr) {
        wchar_t host[96]={},path[8192]={};
        if (output) {
            if (!pkg.size) return Invalid;
            wcscpy(host,L"github.com");
            swprintf(path,8192,L"/%ls/releases/download/v%hs/LuuLy-Desktop-%hs-Win11-x64.zip",
                     repo,pkg.name,pkg.name);
        } else {
            wcscpy(host,L"raw.githubusercontent.com");
            wcscpy(path,feed);
        }
        Internet session(WinHttpOpen(L"LuuLy-Desktop",WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                                     WINHTTP_NO_PROXY_NAME,WINHTTP_NO_PROXY_BYPASS,0));
        if (!session.h || !WinHttpSetTimeouts(session.h,5000,5000,5000,15000)) return Offline;
        for (unsigned hop=0;hop<3;hop++) {
            if (stopped()) return Cancelled;
            Internet conn(WinHttpConnect(session.h,host,INTERNET_DEFAULT_HTTPS_PORT,0));
            if (!conn.h) return Offline;
            Internet req(WinHttpOpenRequest(conn.h,L"GET",path,nullptr,nullptr,nullptr,
                                            WINHTTP_FLAG_SECURE|WINHTTP_FLAG_REFRESH));
            DWORD flags=WINHTTP_DISABLE_REDIRECTS|WINHTTP_DISABLE_COOKIES|WINHTTP_DISABLE_AUTHENTICATION;
            if (!req.h || !WinHttpSetOption(req.h,WINHTTP_OPTION_DISABLE_FEATURE,&flags,sizeof(flags)) ||
                !WinHttpSendRequest(req.h,nullptr,0,nullptr,0,0,0) ||
                !WinHttpReceiveResponse(req.h,nullptr)) return Offline;
            DWORD code=0,n=sizeof(code);
            if (!WinHttpQueryHeaders(req.h,WINHTTP_QUERY_STATUS_CODE|WINHTTP_QUERY_FLAG_NUMBER,
                                     nullptr,&code,&n,nullptr)) return Offline;
            if (code==200) return receive(req.h,output);
            if (code==404) return Unavailable;
            if (!output || (code!=301 && code!=302 && code!=303 && code!=307 && code!=308))
                return Offline;
            wchar_t location[8192]={};
            n=sizeof(location)-sizeof(wchar_t);
            if (!WinHttpQueryHeaders(req.h,WINHTTP_QUERY_LOCATION,nullptr,location,&n,nullptr) ||
                !redirect(location,host,path)) return Invalid;
        }
        return Invalid;
    }
};

inline bool verified(HANDLE f, const release::Package &pkg) {
    LARGE_INTEGER position{},len{};
    if (!pkg.size || !GetFileSizeEx(f,&len) || len.QuadPart!=pkg.size ||
        !SetFilePointerEx(f,position,nullptr,FILE_BEGIN)) return false;
    BCRYPT_ALG_HANDLE algorithm=nullptr;
    BCRYPT_HASH_HANDLE hash=nullptr;
    BYTE buf[32768],sum[32];
    bool ok=BCryptOpenAlgorithmProvider(&algorithm,BCRYPT_SHA256_ALGORITHM,nullptr,0)==0 &&
            BCryptCreateHash(algorithm,&hash,nullptr,0,nullptr,0,0)==0;
    while (ok) {
        DWORD bytes=0;
        ok=ReadFile(f,buf,sizeof(buf),&bytes,nullptr)!=FALSE;
        if (!ok || !bytes) break;
        ok=BCryptHashData(hash,buf,bytes,0)==0;
    }
    ok=ok && BCryptFinishHash(hash,sum,sizeof(sum),0)==0 && !memcmp(sum,pkg.sha,sizeof(sum));
    if (hash) BCryptDestroyHash(hash);
    if (algorithm) BCryptCloseAlgorithmProvider(algorithm,0);
    return ok;
}

// Extract only a byte-for-byte match to the published package. Keep the
// verified file locked against writes, renaming and deletion during extraction.
inline Result unpack(const wchar_t *folder,const wchar_t *path,const release::Package &pkg,
                     wchar_t (&file)[MAX_PATH]) {
    upgrade::Handle lock(CreateFileW(path,GENERIC_READ,FILE_SHARE_READ,nullptr,OPEN_EXISTING,0,nullptr));
    if (lock.value==INVALID_HANDLE_VALUE) { lock.value=nullptr; return Disk; }
    if (!verified(lock.value,pkg)) return Invalid;
    wchar_t system[MAX_PATH]={},cmd[700]={};
    UINT length=GetSystemDirectoryW(system,MAX_PATH);
    if (!length || length>MAX_PATH-10 || !PathAppendW(system,L"tar.exe") || !isfile(system)) return Archive;
    swprintf(cmd,700,L"\"%ls\" -xf package.zip",system);
    STARTUPINFOW si={};
    si.cb=sizeof(si);
    PROCESS_INFORMATION pi={};
    if (!CreateProcessW(system,cmd,nullptr,nullptr,FALSE,CREATE_NO_WINDOW,nullptr,folder,&si,&pi))
        return Archive;
    CloseHandle(pi.hThread);
    upgrade::Handle process(pi.hProcess);
    DWORD rc=1;
    if (WaitForSingleObject(process.value,60000)!=WAIT_OBJECT_0 ||
        !GetExitCodeProcess(process.value,&rc) || rc) return Archive;
    wchar_t engine[MAX_PATH]={},art[MAX_PATH]={};
    if (!PathCombineW(file,folder,L"LuuLy\\LuuLy.exe") ||
        !PathCombineW(engine,folder,L"LuuLy\\Engine\\smooth.exe") ||
        !PathCombineW(art,folder,L"LuuLy\\Art\\Alpenglow.png") ||
        upgrade::versionOf(file)!=pkg.version || !isfile(engine) || !isfile(art)) return Invalid;
    return Ok;
}

inline Result stage(Transfer &job, const wchar_t *base) {
    wchar_t versions[MAX_PATH]={}, folder[MAX_PATH]={}, archive[MAX_PATH]={};
    GUID guid={};
    if (!PathCombineW(versions,base,L"Versions") || FAILED(CoCreateGuid(&guid))) return Disk;
    if (!CreateDirectoryW(versions,nullptr) && GetLastError()!=ERROR_ALREADY_EXISTS) return Disk;
    if (GetFileAttributesW(versions)&FILE_ATTRIBUTE_REPARSE_POINT) return Disk;
    if (wcslen(versions)+wcslen(L"\\-12345678\\LuuLy")+strlen(job.pkg.name)>208) return Disk;
    swprintf(folder,MAX_PATH,L"%ls\\%hs-%08lx",versions,job.pkg.name,guid.Data1);
    if (!PathCombineW(archive,folder,L"package.zip") || !CreateDirectoryW(folder,nullptr)) return Disk;
    HANDLE output=CreateFileW(archive,GENERIC_WRITE,0,nullptr,CREATE_NEW,FILE_ATTRIBUTE_NORMAL,nullptr);
    if (output==INVALID_HANDLE_VALUE) { RemoveDirectoryW(folder); return Disk; }
    Result result=job.fetch(output);
    CloseHandle(output);
    if (job.stopped()) result=Cancelled;
    if (result==Ok) result=unpack(folder,archive,job.pkg,job.file);
    DeleteFileW(archive);
    if (result!=Ok) RemoveDirectoryW(folder);
    return result;
}
} // namespace update_files
