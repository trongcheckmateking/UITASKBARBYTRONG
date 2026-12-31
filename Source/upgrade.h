#pragma once
// Native portable upgrades. Only a deliberate foreground launch can take over.
// Never start another executable found through a shortcut or the registry.
#include <shlwapi.h>
#include <winver.h>

namespace upgrade {
constexpr wchar_t runKey[] = L"Software\\Microsoft\\Windows\\CurrentVersion\\Run";
constexpr wchar_t entry[] = L"LuuLyDesktop";
constexpr wchar_t instance[] = L"Local\\LuuLyDesktop-1";
constexpr UINT migrated = WM_APP + 83;

struct State {
    wchar_t target[MAX_PATH] = {};
    ULONGLONG version = 0;
    bool replaced = false;
    bool resumeDock = false;
    int failures = 0;
    HWND owner = nullptr;
};
static State state;
static HANDLE worker;

struct Handle {
    HANDLE value;
    explicit Handle(HANDLE h = nullptr) : value(h) {}
    ~Handle() { reset(); }
    void reset(HANDLE h = nullptr) { if (value) CloseHandle(value); value=h; }
    Handle(const Handle &) = delete;
    Handle &operator=(const Handle &) = delete;
};

// Check both the product resource and numeric build. The original 3.6.2 is
// build 0. A second folder containing the same build must not steal focus.
static ULONGLONG versionOf(const wchar_t *file) {
    if (!file || _wcsicmp(PathFindFileNameW(file), L"LuuLy.exe") ||
        PathIsRelativeW(file) || PathIsNetworkPathW(file) || !isfile(file)) return 0;
    DWORD ignored = 0, size = GetFileVersionInfoSizeW(file, &ignored);
    if (!size || size > 1024*1024) return 0;
    void *data = HeapAlloc(GetProcessHeap(), 0, size);
    if (!data) return 0;
    void *val = nullptr;
    UINT len = 0;
    ULONGLONG result = 0;
    if (GetFileVersionInfoW(file, 0, size, data) &&
        VerQueryValueW(data, L"\\StringFileInfo\\040904b0\\ProductName", &val, &len) &&
        len && !_wcsicmp(static_cast<wchar_t *>(val), L"Luu Ly Desktop") &&
        VerQueryValueW(data, L"\\StringFileInfo\\040904b0\\OriginalFilename", &val, &len) &&
        len && !_wcsicmp(static_cast<wchar_t *>(val), L"LuuLy.exe") &&
        VerQueryValueW(data, L"\\", &val, &len) && len >= sizeof(VS_FIXEDFILEINFO)) {
        const auto *info = static_cast<const VS_FIXEDFILEINFO *>(val);
        if (info->dwSignature == VS_FFI_SIGNATURE)
            result = (ULONGLONG(info->dwFileVersionMS) << 32) | info->dwFileVersionLS;
    }
    HeapFree(GetProcessHeap(), 0, data);
    return result;
}
static bool earlier(const wchar_t *file) {
    if (!*file || !_wcsicmp(file,state.target)) return false;
    ULONGLONG v = versionOf(file);
    return v && v < state.version;
}
static bool sameUser(HANDLE process) {
    Handle oldToken, ourToken;
    if (!OpenProcessToken(process, TOKEN_QUERY, &oldToken.value) ||
        !OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &ourToken.value)) return false;
    alignas(TOKEN_USER) BYTE oldInfo[sizeof(TOKEN_USER)+SECURITY_MAX_SID_SIZE];
    alignas(TOKEN_USER) BYTE ourInfo[sizeof(oldInfo)];
    DWORD needed;
    return GetTokenInformation(oldToken.value, TokenUser, oldInfo, sizeof(oldInfo), &needed) &&
           GetTokenInformation(ourToken.value, TokenUser, ourInfo, sizeof(ourInfo), &needed) &&
           EqualSid(reinterpret_cast<TOKEN_USER *>(oldInfo)->User.Sid,
                    reinterpret_cast<TOKEN_USER *>(ourInfo)->User.Sid);
}

enum class Result { Start, Existing, Failed };
static Result handoff(Handle &single, bool foreground) {
    single.reset(CreateMutexW(nullptr, FALSE, instance));
    if (!single.value) return Result::Failed;
    if (GetLastError() != ERROR_ALREADY_EXISTS) return Result::Start;
    single.reset();  // Do not keep the old instance's named object alive.
    if (!foreground) return Result::Existing;
    HWND other = nullptr;
    for (int n=0; n<40 && !other; ++n) {
        other=FindWindowW(windowClass,nullptr);
        if (!other) Sleep(50);
    }
    DWORD pid=0;
    if (!other || !GetWindowThreadProcessId(other,&pid) || !pid) return Result::Failed;
    Handle process(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | SYNCHRONIZE,FALSE,pid));
    wchar_t src[MAX_PATH]={};
    DWORD chars=MAX_PATH;
    if (!process.value || !sameUser(process.value) ||
        !QueryFullProcessImageNameW(process.value,0,src,&chars)) return Result::Failed;
    if (!earlier(src)) {
        ShowWindow(other, SW_RESTORE);
        SetForegroundWindow(other);
        return Result::Existing;
    }
    HWND oldDock=owned();
    DWORD dockPid=0;
    if (oldDock) GetWindowThreadProcessId(oldDock, &dockPid);
    Handle dockProcess(dockPid ? OpenProcess(SYNCHRONIZE,FALSE,dockPid) : nullptr);
    DWORD current=0;
    if (!GetWindowThreadProcessId(other,&current) || current != pid ||
        !PostMessageW(other,QUIT_ALL_MSG,0,0) ||
        WaitForSingleObject(process.value,30000)!=WAIT_OBJECT_0) return Result::Failed;
    if (dockProcess.value && WaitForSingleObject(dockProcess.value,6000)!=WAIT_OBJECT_0)
        return Result::Failed;
    single.reset(CreateMutexW(nullptr,FALSE,instance));
    if (!single.value || GetLastError()==ERROR_ALREADY_EXISTS || owned()) return Result::Failed;
    state.replaced=true;
    state.resumeDock=oldDock != nullptr;
    return Result::Start;
}

// Accept only the exact command written by install.rs. Never create a Run
// value, enable a disabled StartupApproved entry or touch standalone Smooth.
static bool oldLogin(wchar_t (&command)[320]) {
    DWORD n=sizeof(command);
    if (RegGetValueW(HKEY_CURRENT_USER,runKey,entry,RRF_RT_REG_SZ,nullptr,command,&n)!=ERROR_SUCCESS ||
        command[0]!=L'"') return false;
    wchar_t *end=wcschr(command+1,L'"');
    if (!end || _wcsicmp(end,L"\" --background") || end-command>=MAX_PATH) return false;
    *end=0;
    bool ok=earlier(command+1);
    *end=L'"';
    return ok;
}
static bool updateLogin(const wchar_t *before) {
    HKEY key=nullptr;
    if (RegOpenKeyExW(HKEY_CURRENT_USER,runKey,0,KEY_QUERY_VALUE | KEY_SET_VALUE,&key)!=ERROR_SUCCESS)
        return false;
    wchar_t current[320]={}, next[320]={};
    DWORD bytes=sizeof(current);
    LONG r=RegGetValueW(key,nullptr,entry,RRF_RT_REG_SZ,nullptr,current,&bytes);
    if (r==ERROR_SUCCESS && !wcscmp(current,before)) {
        swprintf(next,320,L"\"%ls\" --background",state.target);
        r=RegSetValueExW(key,entry,0,REG_SZ,reinterpret_cast<const BYTE *>(next),
                         DWORD((wcslen(next)+1)*sizeof(wchar_t)));
    }
    RegCloseKey(key);
    return r==ERROR_SUCCESS || r==ERROR_FILE_NOT_FOUND;
}

static bool retarget(IShellLinkW *link, IPersistFile *file, const wchar_t *path,
                     const WIN32_FIND_DATAW &original) {
    wchar_t previous[MAX_PATH]={}, from[MAX_PATH]={}, to[MAX_PATH]={};
    if (link->GetPath(previous,MAX_PATH,nullptr,SLGP_RAWPATH)!=S_OK || !earlier(previous))
        return true;
    wcscpy(from,previous);
    wcscpy(to,state.target);
    if (!PathRemoveFileSpecW(from) || !PathRemoveFileSpecW(to)) return false;
    wchar_t iconPath[MAX_PATH]={}, directory[MAX_PATH]={};
    int index=0;
    bool changeIcon=SUCCEEDED(link->GetIconLocation(iconPath,MAX_PATH,&index)) &&
                    !_wcsicmp(previous,iconPath);
    bool changeDir=SUCCEEDED(link->GetWorkingDirectory(directory,MAX_PATH)) &&
                   !_wcsicmp(from,directory);
    if (FAILED(link->SetPath(state.target)) ||
        (changeIcon && FAILED(link->SetIconLocation(state.target,index))) ||
        (changeDir && FAILED(link->SetWorkingDirectory(to)))) return false;

    // Stage a copy beside the original. Do not clobber a link being edited.
    wchar_t temp[MAX_PATH]={}, suffix[48]={};
    GUID id={};
    wcscpy(temp,path);
    if (FAILED(CoCreateGuid(&id)) || !StringFromGUID2(id,suffix,40) ||
        !PathRemoveFileSpecW(temp)) return false;
    wcscat(suffix,L".lnk");
    if (!PathAppendW(temp,suffix) || FAILED(file->Save(temp,FALSE))) return false;
    WIN32_FILE_ATTRIBUTE_DATA now={};
    bool changed=GetFileAttributesExW(path,GetFileExInfoStandard,&now) &&
        !(now.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT)) &&
        CompareFileTime(&original.ftLastWriteTime,&now.ftLastWriteTime)==0 &&
        original.nFileSizeLow==now.nFileSizeLow && original.nFileSizeHigh==now.nFileSizeHigh &&
        ReplaceFileW(path,temp,nullptr,0,nullptr,nullptr);
    if (!changed) DeleteFileW(temp);
    else SHChangeNotify(SHCNE_UPDATEITEM,SHCNF_PATHW,path,nullptr);
    return changed;
}
static void shortcut(const wchar_t *path, const WIN32_FIND_DATAW &item) {
    IShellLinkW *link=nullptr;
    if (FAILED(CoCreateInstance(CLSID_ShellLink,nullptr,CLSCTX_INPROC_SERVER,
                                IID_IShellLinkW,reinterpret_cast<void **>(&link)))) {
        ++state.failures;
        return;
    }
    IPersistFile *file=nullptr;
    if (SUCCEEDED(link->QueryInterface(IID_IPersistFile,reinterpret_cast<void **>(&file)))) {
        if (SUCCEEDED(file->Load(path,STGM_READ)) && !retarget(link,file,path,item))
            ++state.failures;
        file->Release();
    }
    link->Release();
}
static void scan(const wchar_t *folder,int depth) {
    wchar_t path[MAX_PATH]={};
    if (PathIsNetworkPathW(folder) || !PathCombineW(path,folder,L"*")) return;
    WIN32_FIND_DATAW item={};
    HANDLE find=FindFirstFileW(path,&item);
    if (find==INVALID_HANDLE_VALUE) return;
    do {
        if ((item.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT) ||
            !wcscmp(item.cFileName,L".") || !wcscmp(item.cFileName,L"..") ||
            !PathCombineW(path,folder,item.cFileName)) continue;
        if (item.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY) {
            if (depth) scan(path,depth-1);
        } else if (!_wcsicmp(PathFindExtensionW(item.cFileName),L".lnk")) {
            shortcut(path,item);
        }
    } while (FindNextFileW(find,&item));
    FindClose(find);
}
static DWORD WINAPI migrate(void *) {
    if (SUCCEEDED(CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED))) {
        wchar_t folder[MAX_PATH]={};
        if (SUCCEEDED(SHGetFolderPathW(nullptr,CSIDL_DESKTOPDIRECTORY,nullptr,0,folder))) scan(folder,0);
        if (SUCCEEDED(SHGetFolderPathW(nullptr,CSIDL_PROGRAMS,nullptr,0,folder))) scan(folder,6);
        if (SUCCEEDED(SHGetFolderPathW(nullptr,CSIDL_APPDATA,nullptr,0,folder)) &&
            PathAppendW(folder,L"Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar"))
            scan(folder,0);
        CoUninitialize();
    } else ++state.failures;
    if (!state.failures) put(L"upgradedPath",state.target);
    PostMessageW(state.owner,migrated,state.failures,0);
    return 0;
}
static void afterOpen(HWND hwnd) {
    wchar_t before[320]={}, last[MAX_PATH]={};
    bool login=oldLogin(before);
    GetPrivateProfileStringW(L"LuuLy",L"upgradedPath",L"",last,MAX_PATH,ini);
    if (!state.replaced && !login && !_wcsicmp(last,state.target)) return;
    if (login && !updateLogin(before)) ++state.failures;
    state.owner=hwnd;
    worker=CreateThread(nullptr,0,migrate,nullptr,0,nullptr);
    if (!worker) PostMessageW(hwnd,migrated,1,0);
}
static void finish() {
    if (worker) {
        WaitForSingleObject(worker,5000);
        CloseHandle(worker);
    }
}
} // namespace upgrade
