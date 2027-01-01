#pragma once
#include "update_files.h"

// All presentation and state transitions run on the UI thread. During a
// transfer the worker owns the package and path, and only progress is shared.
namespace updates {
constexpr UINT requested=WM_APP+84;
constexpr UINT_PTR pollTimer=91, dailyTimer=92;
enum class Phase { Idle, Checking, Available, Downloading, Ready };
static Phase phase=Phase::Idle;
static update_files::Transfer transfer;
static HANDLE thread;
static bool quiet=false, prompting=false;
static LONG lastPercent=-1;
static wchar_t text[140]={}, label[44]={};

static void showStatus(const wchar_t *info, const wchar_t *button=L"Cập nhật") {
    v.updateStatus=info;
    v.updateButton=button;
    v.updateReady=phase==Phase::Available || phase==Phase::Ready;
    v.updating=phase==Phase::Checking;
    paint();
}

static DWORD WINAPI run(void *download) {
    return download ? update_files::stage(transfer,base) : transfer.fetch();
}

static void start(bool download,bool automatic=false) {
    if (thread || closing || v.busy) return;
    quiet=automatic;
    phase=download ? Phase::Downloading : Phase::Checking;
    lastPercent=-1;
    transfer.cancel=transfer.percent=0;
    thread=CreateThread(nullptr,0,run,download ? &transfer : nullptr,0,nullptr);
    if (!thread) {
        phase=Phase::Idle;
        if (!quiet) showStatus(L"Không thể bắt đầu. Hãy thử lại.");
        return;
    }
    if (!quiet)
        showStatus(download ? L"Đang tải bản mới…" : L"Đang kiểm tra trên GitHub…",
                   download ? L"Hủy tải" : L"Đang kiểm tra");
    else v.updating=true;
    SetTimer(mainWnd,pollTimer,120,nullptr);
}

static int day() {
    SYSTEMTIME t;
    GetLocalTime(&t);
    return t.wYear*10000+t.wMonth*100+t.wDay;
}

static void daily() {
    SetTimer(mainWnd,dailyTimer,60*60*1000,nullptr);
    if (get(L"dailyUpdate",0) && phase==Phase::Idle && !thread && !prompting &&
        get(L"lastUpdateDay",0)!=day()) start(false,true);
}

static void poll() {
    if (!thread) return;
    if (WaitForSingleObject(thread,0)!=WAIT_OBJECT_0) {
        if (phase==Phase::Downloading && !transfer.stopped()) {
            LONG value=InterlockedCompareExchange(&transfer.percent,0,0);
            if (value==lastPercent) return;
            lastPercent=value;
            if (value<100) swprintf(text,140,L"Đang tải bản mới · %ld%%",value);
            else wcscpy(text,L"Đang kiểm tra và giải nén…");
            showStatus(text,L"Hủy tải");
        }
        return;
    }
    KillTimer(mainWnd,pollTimer);
    DWORD code=update_files::Offline;
    GetExitCodeThread(thread,&code);
    CloseHandle(thread);
    thread=nullptr;
    bool downloading=phase==Phase::Downloading;
    v.updating=false;
    phase=Phase::Idle;
    if (closing) return;
    using namespace update_files;
    if (transfer.stopped() || code==Cancelled) {
        showStatus(L"Đã hủy tải. Bản hiện tại vẫn chạy.");
    } else if (code!=update_files::Ok) {
        if (quiet) { showStatus(nullptr); return; }
        const wchar_t *why =
            code==Invalid ? L"Gói không khớp. Đã dừng cập nhật." :
            code==Disk ? L"Không ghi được tệp. Kiểm tra ổ đĩa." :
            code==Unavailable ? L"Chưa có gói cập nhật trên GitHub." :
            code==Archive ? L"Không giải nén được gói cập nhật." :
            L"Không kết nối được với GitHub.";
        showStatus(why,L"Thử lại");
    } else if (downloading) {
        phase=Phase::Ready;
        swprintf(text,140,L"Đã xác minh Lưu Ly %hs",transfer.pkg.name);
        showStatus(text,L"Mở bản mới");
    } else {
        num(L"lastUpdateDay",day());
        if (transfer.pkg.version<=upgrade::state.version) {
            showStatus(quiet ? nullptr : L"Đang dùng bản mới nhất.",L"Cập nhật");
        } else if (!transfer.pkg.size) {
            swprintf(text,140,L"Bản %hs chưa có gói tải công khai.",transfer.pkg.name);
            showStatus(text,L"Kiểm tra lại");
        } else {
            phase=Phase::Available;
            swprintf(text,140,L"Có Lưu Ly %hs · %.1f MB",transfer.pkg.name,transfer.pkg.size/1048576.);
            showStatus(text,L"Tải bản mới");
            if (quiet && trayReady) {
                NOTIFYICONDATAW note={};
                note.cbSize=sizeof(note);
                note.hWnd=mainWnd;
                note.uID=1;
                note.uFlags=NIF_INFO;
                note.dwInfoFlags=NIIF_INFO;
                wcscpy(note.szInfoTitle,L"Lưu Ly · Có bản cập nhật");
                swprintf(note.szInfo,256,L"Bản %hs đã sẵn sàng. Mở Lưu Ly để tải.",transfer.pkg.name);
                Shell_NotifyIconW(NIM_MODIFY,&note);
            }
        }
    }
}

static bool openReady() {
    if (upgrade::versionOf(transfer.file)!=transfer.pkg.version ||
        transfer.pkg.version<=upgrade::state.version) return false;
    wchar_t dir[MAX_PATH]={},origin[320]={};
    wcscpy(dir,transfer.file);
    if (!PathRemoveFileSpecW(dir)) return false;
    swprintf(origin,320,L"https://github.com/%ls/releases/download/v%hs/LuuLy-Desktop-%hs-Win11-x64.zip",
             update_files::repo,transfer.pkg.name,transfer.pkg.name);
    // Preserve Windows attachment and reputation checks for the downloaded app.
    IAttachmentExecute *att=nullptr;
    if (FAILED(CoCreateInstance(CLSID_AttachmentServices,nullptr,CLSCTX_INPROC_SERVER,
                                IID_IAttachmentExecute,reinterpret_cast<void **>(&att)))) return false;
    bool ok=att->SetLocalPath(transfer.file)==S_OK && att->SetSource(origin)==S_OK && att->Save()==S_OK;
    att->Release();
    return ok && (INT_PTR)ShellExecuteW(mainWnd,L"open",transfer.file,nullptr,dir,SW_SHOWNORMAL)>32;
}

// A tray request or a request from the dock can initiate a check only.
static void show() {
    if (closing || prompting) return;
    raisePanel();
    if (phase==Phase::Idle) start(false);
    else if (phase==Phase::Checking) {
        quiet=false;
        showStatus(L"Đang kiểm tra trên GitHub…",L"Đang kiểm tra");
    }
}
static void click() {
    if (closing || v.busy || prompting) return;
    if (phase==Phase::Downloading) {
        InterlockedExchange(&transfer.cancel,1);
        showStatus(L"Đang hủy tải…",L"Hủy tải");
    } else if (phase==Phase::Available) {
        start(true);
    } else if (phase==Phase::Ready) {
        prompting=true;
        bool yes=confirm(L"Mở bản mới và đóng phiên Lưu Ly hiện tại? Cài đặt được giữ lại. Thư mục cũ vẫn còn.");
        if (yes && !closing && !openReady())
            alert(L"Windows chưa mở được bản mới. Phiên hiện tại vẫn đang chạy.");
        prompting=false;
    } else if (phase==Phase::Idle) {
        start(false);
    }
}
static void stop() {
    if (thread) {
        InterlockedExchange(&transfer.cancel,1);
        WaitForSingleObject(thread,1500);
        CloseHandle(thread);
    }
}
} // namespace updates
