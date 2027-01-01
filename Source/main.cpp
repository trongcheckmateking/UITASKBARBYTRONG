#define UNICODE
#define _UNICODE
#define NOMINMAX
#define WINVER 0x0A00
#undef _WIN32_WINNT
#define _WIN32_WINNT 0x0A00
#include <windows.h>
#include <windowsx.h>
#include <gdiplus.h>
#include <shlobj.h>
#include <shellapi.h>
#include <dwmapi.h>
#include <bcrypt.h>
#include <tlhelp32.h>
#include "layout.h"
#include "profile.h"
using namespace Gdiplus;
static View v;
static HINSTANCE inst;
static HWND mainWnd, widget;
static constexpr UINT TRAY_EVENT = WM_APP + 81, QUIT_ALL_MSG = WM_APP + 82;
static UINT trayReset;
static bool trayReady = false;
static HICON icon;
static Bitmap *wall, *previewCache;
static float scale = 1, zoom = 1;
static const wchar_t title[] = L"Lưu Ly Desktop", windowClass[] = L"LuuLyDesk.V1";
static wchar_t root[MAX_PATH], base[MAX_PATH], ini[MAX_PATH], photo[MAX_PATH], engine[MAX_PATH],
    home[MAX_PATH], wallPath[MAX_PATH], conf[MAX_PATH];
static bool widgetHover = false, anim = true, closing = false;
static ULONGLONG startWait = 0;
static bool ticking = false;
static double lastFrame = 0;
static double frameTime() {
    static LARGE_INTEGER frequency = {};
    LARGE_INTEGER now = {};
    if (!frequency.QuadPart)
        QueryPerformanceFrequency(&frequency);
    QueryPerformanceCounter(&now);
    return 1000.0 * double(now.QuadPart) / double(frequency.QuadPart);
}
static HANDLE launched = NULL;
static int targetMode = 0;
static bool isfile(const wchar_t *f) {
    DWORD a = GetFileAttributesW(f);
    return a != INVALID_FILE_ATTRIBUTES && !(a & FILE_ATTRIBUTE_DIRECTORY);
}
static void alert(const wchar_t *s) {
    MessageBoxW(mainWnd, s, title, MB_OK | MB_ICONINFORMATION);
}
static bool confirm(const wchar_t *s) {
    return MessageBoxW(mainWnd, s, title, MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES;
}
static bool put(const wchar_t *k, const wchar_t *x) {
    return WritePrivateProfileStringW(L"LuuLy", k, x, ini) != 0;
}
static int get(const wchar_t *k, int fallback) {
    return (int)GetPrivateProfileIntW(L"LuuLy", k, fallback, ini);
}
static void num(const wchar_t *k, int x) {
    wchar_t m[24];
    swprintf(m, 24, L"%d", x);
    put(k, m);
}
static int clamp(int x, int lo, int hi) {
    return x < lo ? lo : (x > hi ? hi : x);
}
static bool windowsTransparency() {
    HIGHCONTRASTW hc = {};
    hc.cbSize = sizeof(hc);
    if (SystemParametersInfoW(SPI_GETHIGHCONTRAST, sizeof(hc), &hc, 0) &&
        (hc.dwFlags & HCF_HIGHCONTRASTON))
        return false;
    DWORD value = 1, bytes = sizeof(value);
    return RegGetValueW(HKEY_CURRENT_USER, L"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
                        L"EnableTransparency", RRF_RT_REG_DWORD, NULL, &value, &bytes) != ERROR_SUCCESS || value != 0;
}
static bool locateFiles() {
    DWORD length=GetModuleFileNameW(NULL, root, MAX_PATH);
    if (!length || length>208)
        return false;
    wchar_t *e = wcsrchr(root, L'\\');
    if (!e)
        return false;
    *e = 0;
    swprintf(engine, MAX_PATH, L"%ls\\Engine\\smooth.exe", root);
    swprintf(photo, MAX_PATH, L"%ls\\Art\\Alpenglow.png", root);
    if (FAILED(SHGetFolderPathW(NULL, CSIDL_LOCAL_APPDATA, NULL, 0, base)) || wcslen(base) > 196)
        return false;
    wcscat(base, L"\\LuuLyDesktop");
    swprintf(ini, MAX_PATH, L"%ls\\settings.ini", base);
    swprintf(home, MAX_PATH, L"%ls\\Dock", base);
    swprintf(conf, MAX_PATH, L"%ls\\config.toml", home);
    swprintf(wallPath, MAX_PATH, L"%ls\\Alpenglow.png", base);
    return true;
}
static bool initPaths() {
    if (!locateFiles()) return false;
    CreateDirectoryW(base, NULL);
    CreateDirectoryW(home, NULL);
    if (!isfile(ini)) {
        FILE *f = _wfopen(ini, L"wb");
        if (!f)
            return false;
        fputc(255, f);
        fputc(254, f);
        fclose(f);
    }
    Options &o = v.o;
    o.theme = clamp(get(L"theme", 0), 0, 3);
    v.transparency = windowsTransparency();
    v.panelTint = clamp(get(L"panelTint", 1), 0, 2);
    // Keep explicit solid and legacy soft choices. The first clear build
    // allowed browser text to shine through the controller.
    if (!get(L"frostedPanel",0)) {
        if (!v.o.theme && !v.panelTint) v.panelTint=1;
        num(L"panelTint",v.panelTint);
        num(L"frostedPanel",1);
    }
    if (get(L"appliedTheme", -1) < 0)
        num(L"appliedTheme", o.theme);
    o.size = clamp(get(L"size", 1), 0, 2);
    if (!get(L"sizePending", 0)) {
        if (FILE *f = _wfopen(conf, L"rb")) {
            readIconSize(f, o);
            fclose(f);
        }
    }
    o.align = clamp(get(L"dockAlign", 0), 0, 2);
    o.top = clamp(get(L"top", 0), 0, 3);
    o.widget = get(L"widget", 1) != 0;
    o.autohide = clamp(get(L"hide", 0), 0, 2);
    v.controls = get(L"controls", 0) != 0;
    v.quick = get(L"quickPage", get(L"controls", -1) < 0) != 0;
    v.section = clamp(get(L"section", 0), 0, 3);
    o.zoom = get(L"zoom", 1) != 0;
    o.minutes = clamp(get(L"focus", 1), 0, 2);
    for (int i = 0; i < PREF_COUNT; i++)
        o.tools[i] = get(keys[i], o.tools[i]) != 0;
    // Profiles from 3.4.1 stored these two choices only in the live dock.
    if (get(keys[FULLSCREEN_HIDE], -1) < 0 || get(keys[MOVE_DOCK], -1) < 0) {
        if (FILE *f = _wfopen(conf, L"rb")) {
            importQuickChoices(f, o, get(keys[FULLSCREEN_HIDE], -1) < 0, get(keys[MOVE_DOCK], -1) < 0);
            fclose(f);
        }
    }
    v.timer.reset(o.minutes);
    v.wall = get(L"wall", 0) != 0;
    return true;
}
static void save() {
    auto &o = v.o;
    num(L"theme", o.theme);
    num(L"panelTint", v.panelTint);
    num(L"size", o.size);
    num(L"top", o.top);
    num(L"controls", v.controls);
    num(L"quickPage", v.quick);
    num(L"section", v.section);
    num(L"dockAlign", o.align);
    num(L"hide", o.autohide);
    num(L"widget", o.widget);
    num(L"zoom", o.zoom);
    num(L"focus", o.minutes);
    for (int i = 0; i < PREF_COUNT; i++)
        num(keys[i], o.tools[i]);
}
static bool presetChosen = false;
static bool writeTheme() {
    wchar_t temp[MAX_PATH], bak[MAX_PATH];
    swprintf(temp, MAX_PATH, L"%ls.new", conf);
    swprintf(bak, MAX_PATH, L"%ls.bak", conf);
    FILE *old = isfile(conf) ? _wfopen(conf, L"rb") : NULL;
    if (isfile(conf) && !old)
        return false;
    FILE *f = _wfopen(temp, L"wb");
    // The first preset used to be Pha lê. Migrate its material once and
    // retain later changes to the individual dock controls on every restart.
    const bool upgradeGlass = v.o.theme == 0 && get(L"clearMaterial", 0) == 0;
    bool ok = f && patchProfile(old, f, v.o, !presetChosen && !upgradeGlass && get(L"appliedTheme", v.o.theme) == v.o.theme,
                                 get(L"sizePending", 0) != 0);
    if (old)
        fclose(old);
    if (f && fclose(f) != 0)
        ok = false;
    if (ok && isfile(conf))
        ok = CopyFileW(conf, bak, FALSE) != FALSE;
    if (ok)
        ok = MoveFileExW(temp, conf, MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH) != FALSE;
    if (!ok)
        DeleteFileW(temp);
    else {
        presetChosen = false;
        num(L"sizePending", 0);
        if (v.o.theme == 0) num(L"clearMaterial", 1);
        num(L"appliedTheme", v.o.theme);
    }
    return ok;
}
// Pin to the modified dock build. This checks consistency only, not trust.
static HANDLE verifyEngine() {
    HANDLE f =
        CreateFileW(engine, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
    if (f == INVALID_HANDLE_VALUE)
        return NULL;
    static const BYTE expected[] = {0xf7, 0x6d, 0xcc, 0x95, 0xc3, 0x2e, 0xad, 0xb5, 0xdc, 0x64, 0x44, 0x23, 0x4f, 0xd1, 0x66, 0x7d, 0xd5, 0x55, 0x76, 0x41, 0xb7, 0x04, 0xe0, 0xdc, 0x1a, 0xbd, 0x91, 0xcc, 0xcb, 0x39, 0xcd, 0xe1};
    BCRYPT_ALG_HANDLE alg = NULL;
    BCRYPT_HASH_HANDLE hash = NULL;
    BYTE bytes[16384], sum[32];
    DWORD n = 0;
    bool ok = BCryptOpenAlgorithmProvider(&alg, BCRYPT_SHA256_ALGORITHM, NULL, 0) == 0 &&
              BCryptCreateHash(alg, &hash, NULL, 0, NULL, 0, 0) == 0;
    while (ok) {
        ok = ReadFile(f, bytes, sizeof(bytes), &n, NULL) != 0;
        if (!ok || !n)
            break;
        ok = BCryptHashData(hash, bytes, n, 0) == 0;
    }
    ok = ok && BCryptFinishHash(hash, sum, 32, 0) == 0 && !memcmp(sum, expected, 32);
    if (hash)
        BCryptDestroyHash(hash);
    if (alg)
        BCryptCloseAlgorithmProvider(alg, 0);
    if (!ok) {
        CloseHandle(f);
        return NULL;
    }
    return f;
}
static HWND owned() {
    return FindWindowW(L"SmoothShellHost", home);
}
static bool otherDock() {
    if (FindWindowW(L"SmoothShellHost", NULL) && !owned())
        return true;
    HANDLE snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
    if (snap == INVALID_HANDLE_VALUE)
        return false;
    PROCESSENTRY32W pe = {};
    pe.dwSize = sizeof(pe);
    bool blocked = false;
    if (Process32FirstW(snap, &pe)) {
        do {
            if (!_wcsnicmp(pe.szExeFile, L"HaoThienDepTrai", 15)) {
                blocked = true;
                break;
            }
        } while (Process32NextW(snap, &pe));
    }
    CloseHandle(snap);
    return blocked;
}
static HANDLE smooth(const wchar_t *args) {
    HANDLE lock = verifyEngine();
    if (!lock) {
        alert(L"Thiếu tệp Lưu Ly Dock 3.6.4 hoặc nội dung đã thay đổi. Hãy kiểm tra lại thư mục Engine.");
        return NULL;
    }
    STARTUPINFOW si = {};
    si.cb = sizeof(si);
    PROCESS_INFORMATION pi = {};
    wchar_t line[600];
    swprintf(line, 600, L"\"%ls\" %ls", engine, args);
    // Only the child inherits this temporary override. No system environment changes.
    wchar_t prev[32768] = {};
    DWORD n = GetEnvironmentVariableW(L"SMOOTH_HOME", prev, 32768);
    bool ok = SetEnvironmentVariableW(L"SMOOTH_HOME", home) &&
              CreateProcessW(engine, line, NULL, NULL, FALSE, 0, NULL, root, &si, &pi);
    SetEnvironmentVariableW(L"SMOOTH_HOME", n ? prev : NULL);
    CloseHandle(lock);
    if (!ok) {
        alert(L"Windows chưa mở được Lưu Ly Dock. Xem phần xử lý lỗi trong hướng dẫn.");
        return NULL;
    }
    CloseHandle(pi.hThread);
    return pi.hProcess;
}
static bool cachedBase = false;
static void paint() {
    cachedBase = false;
    if (mainWnd)
        InvalidateRect(mainWnd, NULL, FALSE);
}
static void motion();
static void syncChoices() {
    FILE *f = _wfopen(conf, L"rb");
    if (!f)
        return;
    readIconSize(f, v.o);
    rewind(f);
    char line[8192];
    bool bar = false;
    int side = 0;
    while (fgets(line, sizeof(line), f)) {
        if (*line == '[')
            bar = !strncmp(line, "[bar]", 5);
        if (!bar)
            continue;
        char key[64] = {}, val[64] = {};
        if (sscanf(line, "%63s = %63s", key, val) != 2)
            continue;
        if (!strcmp(key, "dock_align") && val[0] >= '0' && val[0] <= '2')
            v.o.align = val[0] - '0';
        if (!strcmp(key, "rail") && (val[0] == '2' || val[0] == '3'))
            side = val[0] - '0';
        if (!strcmp(key, "hide"))
            v.o.autohide = !strcmp(val, "\"covered\"") ? 2 : !strcmp(val, "\"always\"");
        if (!strcmp(key, "edge"))
            v.o.top = !strcmp(val, "\"top\"");
        if (!strcmp(key, "magnify") && v.o.theme != 3 && (!strcmp(val, "true") || !strcmp(val, "false")))
            v.o.zoom = !strcmp(val, "true");
        for (int i = 0; i < PREF_COUNT; i++)
            if (!strcmp(key, fields[i]) && (!strcmp(val, "true") || !strcmp(val, "false")))
                v.o.tools[i] = !strcmp(val, "true");
    }
    fclose(f);
    if (side)
        v.o.top = side;
    save();
    motion();
}
static void mode(int m) {
    if (!m && v.mode)
        syncChoices();
    v.mode = m;
    v.busy = false;
    v.focus = 0;
    v.hot = 0;
    v.n = 0;
    v.status = NULL;
    targetMode = 0;
    for (float &a : v.alpha)
        a = 0;
    if (launched) {
        CloseHandle(launched);
        launched = NULL;
    }
    KillTimer(mainWnd, 4);
    paint();
}
static void dock(int m, bool atLogin = false) {
    if (v.busy)
        return;
    if (m && otherDock()) {
        alert(L"Hãy thoát bản Smooth hoặc Hạo Thiên đang mở trước khi dùng dock Lưu Ly.");
        return;
    }
    if (m && owned()) {
        mode(clamp(get(L"mode", 1), 1, 2));
        return;
    }
    if (m == 2 && !atLogin &&
        !confirm(L"Lưu Ly Dock sẽ tạm ẩn thanh tác vụ và dùng phím Win, Win + S, Win + W, Win + "
                 L"Tab cho Lưu Ly. Chọn Dừng dock "
                 L"hoặc Thoát hẳn để trả lại thanh cũ. Tiếp tục?"))
        return;
    if (m && !get(L"notice3", 0)) {
        if (!confirm(L"Lưu Ly Dock 3.6.4 dùng mã Smooth đã sửa đổi. Tệp chưa ký số. Chỉ tiếp tục nếu bạn tin "
                     L"cậy nguồn tệp. Mở dock?"))
            return;
        num(L"notice3", 1);
    }
    if (m && !writeTheme()) {
        alert(L"Không thể cập nhật hồ sơ riêng của dock. Kiểm tra quyền ghi hoặc tệp config.toml trong thư "
              L"mục LuuLyDesktop\\Dock.");
        return;
    }
    launched = smooth(m == 1 ? L"--try" : m == 2 ? L"" : L"--quit");
    if (!launched) {
        if (closing && confirm(L"Không thể điều khiển dock. Bạn có muốn chỉ đóng bảng Lưu Ly? Hãy khôi phục "
                               L"tệp gốc rồi dùng Khoi-phuc.cmd nếu thanh tác vụ bị ẩn."))
            DestroyWindow(mainWnd);
        closing = false;
        return;
    }
    targetMode = m;
    startWait = GetTickCount64();
    v.busy = true;
    v.n = 0;
    v.focus = 0;
    v.status = m ? L"Đang mở Lưu Ly Dock…" : L"Đang trả lại thanh Windows…";
    if (m)
        num(L"mode", m);
    SetTimer(mainWnd, 4, 100, NULL);
    paint();
}
static void pollDock() {
    auto elapsed = GetTickCount64() - startWait;
    bool ended = WaitForSingleObject(launched, 0) == WAIT_OBJECT_0;
    if (targetMode && owned()) {
        mode(targetMode);
        if (closing)
            dock(0);
        return;
    }
    if (!targetMode && ended && !owned()) {
        mode(0);
        if (closing)
            DestroyWindow(mainWnd);
        return;
    }
    if (elapsed > 14000 || (targetMode && ended && elapsed > 1500)) {
        bool stop = !targetMode;
        closing = false;
        mode(owned() ? get(L"mode", 1) : 0);
        if (!IsWindowVisible(mainWnd))
            ShowWindow(mainWnd, SW_RESTORE);
        alert(stop ? L"Dock chưa thoát. Hãy dùng Khoi-phuc.cmd trong thư mục Lưu Ly."
                   : L"Chưa xác nhận được dock. Kiểm tra Windows 11 x64 và các tệp trong thư mục Engine.");
    }
}
static void wallpaper() {
    // Change a single static image only. Keep the old path, never overwrite the source.
    IDesktopWallpaper *d = NULL;
    HRESULT hr =
        CoCreateInstance(CLSID_DesktopWallpaper, NULL, CLSCTX_ALL, IID_IDesktopWallpaper, (void **)&d);
    if (FAILED(hr)) {
        alert(L"Windows chưa cho phép truy cập hình nền.");
        return;
    }
    LPWSTR current = NULL;
    DESKTOP_SLIDESHOW_STATE st = {};
    wchar_t prev[MAX_PATH] = {};
    UINT count = 0;
    bool ok = SUCCEEDED(d->GetMonitorDevicePathCount(&count)) && count == 1 && SUCCEEDED(d->GetStatus(&st)) &&
              !(st & DSS_SLIDESHOW) && d->GetWallpaper(NULL, &current) == S_OK && current && *current &&
              wcslen(current) < MAX_PATH && isfile(current);
    if (v.wall) {
        if (!ok || _wcsicmp(current, wallPath)) {
            alert(L"Hình nền đã đổi hoặc cách thiết lập màn hình đã thay đổi. Lưu Ly giữ nguyên lựa chọn "
                  L"hiện tại. Đường dẫn cũ nằm ở mục previous trong settings.ini.");
            if (ok) {
                num(L"wall", 0);
                v.wall = false;
            }
        } else if (!GetPrivateProfileStringW(L"LuuLy", L"previous", L"", prev, MAX_PATH, ini) ||
                   !isfile(prev) || FAILED(d->SetWallpaper(NULL, prev))) {
            alert(L"Chưa phục hồi được ảnh cũ. Hãy chọn lại ảnh trong Cài đặt Windows > Cá nhân hóa.");
        } else {
            v.wall = false;
            num(L"wall", 0);
        }
    } else if (!ok || !_wcsicmp(current, wallPath)) {
        alert(L"Đổi nhanh hỗ trợ một màn hình dùng một ảnh tĩnh khác. Với bộ trình chiếu, nhiều màn hình "
              L"hoặc nền đặc, hãy tự chọn Art\\Alpenglow.png trong Cài đặt Windows.");
    } else if (confirm(L"Đặt ảnh núi tuyết làm nền? Lưu Ly lưu đường dẫn ảnh tĩnh cũ để khôi phục. Nếu dùng "
                       L"Windows Spotlight, hãy chọn Không để giữ chế độ đó.")) {
        if (!CopyFileW(photo, wallPath, FALSE) || !put(L"previous", current) || !put(L"wall", L"1") ||
            FAILED(d->SetWallpaper(NULL, wallPath))) {
            num(L"wall", 0);
            alert(L"Không đặt được ảnh nền. Bạn có thể chọn ảnh trong thư mục Art bằng Cài đặt Windows.");
        } else
            v.wall = true;
    }
    CoTaskMemFree(current);
    d->Release();
    paint();
}
struct Painter {
    Graphics &g;
    float ratio;
    Painter(Graphics &gr, float factor) : g(gr), ratio(factor) {
        g.SetPageUnit(UnitPixel);
        g.ScaleTransform(factor, factor);
        g.SetSmoothingMode(SmoothingModeAntiAlias);
        g.SetInterpolationMode(InterpolationModeHighQualityBicubic);
        g.SetTextRenderingHint(TextRenderingHintAntiAliasGridFit);
    }
    void path(GraphicsPath &b, float x, float y, float w, float h, float r) {
        float a = 2 * r;
        if (a < .1f) {
            b.AddRectangle(RectF(x, y, w, h));
            return;
        }
        b.AddArc(x, y, a, a, 180, 90);
        b.AddArc(x + w - a, y, a, a, 270, 90);
        b.AddArc(x + w - a, y + h - a, a, a, 0, 90);
        b.AddArc(x, y + h - a, a, a, 90, 90);
        b.CloseFigure();
    }
    void rect(float x, float y, float w, float h, float r, U fill, U stroke = 0, float thick = 1) {
        GraphicsPath b;
        path(b, x, y, w, h, r);
        if (fill) {
            SolidBrush brush{Color(fill)};
            g.FillPath(&brush, &b);
        }
        if (stroke) {
            Pen pn(Color(stroke), thick);
            g.DrawPath(&pn, &b);
        }
    }
    void line(float x, float y, float x2, float y2, float k, U c) {
        Pen pn(Color(c), k);
        pn.SetLineCap(LineCapRound, LineCapRound, DashCapRound);
        g.DrawLine(&pn, x, y, x2, y2);
    }
    void txt(const wchar_t *s, float x, float y, float w, float h, float sz, U c, int align = 1,
             bool bold = false, bool light = false) {
        FontFamily fam(light ? L"Segoe UI Light" : bold ? L"Segoe UI Semibold" : L"Segoe UI");
        FontFamily regular(L"Segoe UI");
        Font font(fam.IsAvailable() ? &fam : &regular, sz, FontStyleRegular, UnitPixel);
        SolidBrush brush{Color(c)};
        StringFormat sf(StringFormat::GenericTypographic());
        sf.SetAlignment((StringAlignment)align);
        sf.SetLineAlignment(StringAlignmentCenter);
        sf.SetFormatFlags(StringFormatFlagsNoWrap | StringFormatFlagsNoClip);
        g.DrawString(s, -1, &font, RectF(x, y, w, h), &sf, &brush);
    }
    void logo(float x, float y, float s) {
        Bitmap b(icon);
        g.DrawImage(&b, x, y, s, s);
    }
    void photo(float x, float y, float w, float h, float radius) {
        if (!wall || !wall->GetWidth())
            return;
        // Scale and clip the photo only on first paint or when the window changes DPI.
        int dw = (int)ceilf(w * ratio), dh = (int)ceilf(h * ratio);
        if (!previewCache || (int)previewCache->GetWidth() != dw || (int)previewCache->GetHeight() != dh) {
            delete previewCache;
            previewCache = new Bitmap(dw, dh, PixelFormat32bppPARGB);
            if (!previewCache)
                return;
            Graphics q(previewCache);
            q.Clear(Color(0u));
            q.SetPageUnit(UnitPixel);
            q.SetInterpolationMode(InterpolationModeHighQualityBicubic);
            GraphicsPath b;
            path(b, 0, 0, dw, dh, radius * ratio);
            q.SetClip(&b);
            float a = wall->GetWidth(), c = wall->GetHeight(), f = fmaxf(dw / a, dh / c);
            q.DrawImage(wall, (dw - a * f) / 2, (dh - c * f) * .40f, a * f, c * f);
        }
        g.DrawImage(previewCache, x, y, w, h);
    }
};
struct PanelSurface {
    HDC dc = nullptr;
    HBITMAP dib = nullptr;
    HGDIOBJ prior = nullptr;
    Bitmap *image = nullptr;
    int width = 0, height = 0;
    void reset() {
        delete image;
        image = nullptr;
        if (dc && prior) SelectObject(dc, prior);
        if (dib) DeleteObject(dib);
        if (dc) DeleteDC(dc);
        dc = nullptr;
        dib = nullptr;
        prior = nullptr;
        width = height = 0;
    }
    bool prepare(int w, int h) {
        if (image && width == w && height == h) return true;
        reset();
        BITMAPINFO info = {};
        info.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        void *pixels = nullptr;
        dc = CreateCompatibleDC(nullptr);
        if (dc) dib = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &pixels, nullptr, 0);
        if (dib && pixels) {
            prior = SelectObject(dc, dib);
            if (prior && prior != HGDI_ERROR)
                image = new Bitmap(w, h, w*4, PixelFormat32bppPARGB, (BYTE *)pixels);
        }
        if (!image || image->GetLastStatus() != Ok) { reset(); return false; }
        width = w;
        height = h;
        return true;
    }
    bool render(View &view, float k, int w, int h) {
        if (!prepare(w,h)) return false;
        Graphics g(image);
        if (g.Clear(Color(0u)) != Ok) return false;
        Painter painter(g, k);
        panel(painter, view);
        g.Flush(FlushIntentionSync);
        return true;
    }
    bool present(HWND window) {
        POINT src = {};
        SIZE sz = {width, height};
        BLENDFUNCTION blend = {AC_SRC_OVER, 0, 255, AC_SRC_ALPHA};
        return UpdateLayeredWindow(window, nullptr, nullptr, &sz, dc, &src, 0, &blend, ULW_ALPHA) != FALSE;
    }
};
static PanelSurface surface, resting;
static int backdropMode = -1;
static bool acrylic = false;
static void panelMaterial(HWND h) {
    int requested = v.transparency && v.o.theme==0 && v.panelTint==1 ? 1 : 0;
    if (backdropMode==requested) return;
    backdropMode=requested;
    cachedBase=false;
    LONG_PTR flags=GetWindowLongPtrW(h,GWL_EXSTYLE);
    if (requested) {
        // System acrylic needs a redirected, non-layered HWND. The DIB below
        // supplies premultiplied foreground pixels over the extended frame.
        SetWindowLongPtrW(h,GWL_EXSTYLE,flags & ~WS_EX_LAYERED);
        MARGINS margins={-1,-1,-1,-1};
        int transient=3; // DWMSBT_TRANSIENTWINDOW
        if (SUCCEEDED(DwmExtendFrameIntoClientArea(h,&margins)) &&
            SUCCEEDED(DwmSetWindowAttribute(h,38,&transient,sizeof(transient)))) {
            acrylic=true;
            return;
        }
    }
    int off=1;
    MARGINS zero={};
    DwmSetWindowAttribute(h,38,&off,sizeof(off));
    DwmExtendFrameIntoClientArea(h,&zero);
    SetWindowLongPtrW(h,GWL_EXSTYLE,flags | WS_EX_LAYERED);
    acrylic=false;
}

// A hover changes a few rounded highlights. Keep text, icons and outlines
// in a separate DIB until data, layout or DPI changes. Only the animated
// miniature needs a fresh layout while its icon sizes are changing.
static bool renderContent(int w,int h) {
    if (v.alpha[MINIATURE] > 0.f) {
        cachedBase=false;
        return surface.render(v,scale,w,h);
    }
    if (!cachedBase || resting.width!=w || resting.height!=h) {
        float alpha[CMD_MAX];
        memcpy(alpha,v.alpha,sizeof(alpha));
        memset(v.alpha,0,sizeof(v.alpha));
        cachedBase=resting.render(v,scale,w,h);
        memcpy(v.alpha,alpha,sizeof(alpha));
        if (!cachedBase) return surface.render(v,scale,w,h);
    }
    if (!surface.prepare(w,h) ||
        !BitBlt(surface.dc,0,0,w,h,resting.dc,0,0,SRCCOPY))
        return surface.render(v,scale,w,h);
    GdiFlush();
    Graphics g(surface.image);
    Painter painter(g,scale);
    for (int i=0; i<v.n; ++i) {
        const auto &q=v.hit[i];
        float a=v.alpha[q.id];
        if (a>.005f) painter.rect(q.x,q.y,q.w,q.h,q.radius,withAlpha(white,int(a*23)));
    }
    g.Flush(FlushIntentionSync);
    return true;
}
static void renderPanel(HWND h, HDC paintDC) {
    RECT r = {};
    GetClientRect(h, &r);
    if (r.right <= 0 || r.bottom <= 0 || IsIconic(h)) return;
    panelMaterial(h);
    if (!renderContent(r.right,r.bottom)) return;
    if (acrylic) {
        HDC dest = paintDC ? paintDC : GetDC(h);
        if (dest) BitBlt(dest,0,0,r.right,r.bottom,surface.dc,0,0,SRCCOPY);
        if (!paintDC && dest) ReleaseDC(h,dest);
        return;
    }
    auto style = GetWindowLongPtrW(h, GWL_EXSTYLE);
    if (style & WS_EX_LAYERED) {
        if (surface.present(h)) return;
        // Preserve a usable controller on a failed compositor update.
        SetWindowLongPtrW(h, GWL_EXSTYLE, style & ~WS_EX_LAYERED);
        InvalidateRect(h, nullptr, FALSE);
    }
    if (paintDC) {
        Graphics screen(paintDC);
        screen.SetPageUnit(UnitPixel);
        screen.Clear(Color(0xff10111bu));
        screen.DrawImage(surface.image, 0, 0, (int)r.right, (int)r.bottom);
    }
}
static bool tick() {
    SYSTEMTIME st;
    GetLocalTime(&st);
    wchar_t s[16];
    swprintf(s, 16, L"%02d:%02d", st.wHour, st.wMinute);
    bool diff = wcscmp(s, v.hour) != 0;
    wcscpy(v.hour, s);
    swprintf(v.compact, 12, L"%02d/%02d", st.wDay, st.wMonth);
    swprintf(v.date, 80, L"%ls    ·    %d THÁNG %d", dates[st.wDayOfWeek], st.wDay, st.wMonth);
    swprintf(v.shortDate, 60, L"%ls, %d tháng %d", days[st.wDayOfWeek], st.wDay, st.wMonth);
    int old = v.timer.seconds();
    if (v.timer.step(GetTickCount64())) {
        MessageBeep(MB_ICONINFORMATION);
        FlashWindow(mainWnd, TRUE);
    }
    return diff || v.timer.seconds() != old;
}
static RECT work() {
    RECT r = {};
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &r, 0);
    return r;
}
static void drawWidget(bool reposition = false) {
    if (!widget || !v.o.widget)
        return;
    RECT a = work(), r = {};
    GetWindowRect(widget, &r);
    zoom = fminf(GetDpiForWindow(widget) / 96.0f,
                 fminf((a.right - a.left) * .95f / WWIDGET, (a.bottom - a.top) * .42f / HWIDGET));
    int w = (int)ceilf(WWIDGET * zoom), h = (int)ceilf(HWIDGET * zoom);
    int x = r.left, y = r.top;
    if (reposition) {
        x = get(L"left", (a.left + a.right - w) / 2);
        y = get(L"upper", a.top + (a.bottom - a.top) * 13 / 100);
        x = clamp(x, a.left, a.right - w);
        y = clamp(y, a.top, a.bottom - h);
    }
    HDC screen = GetDC(NULL), dc = CreateCompatibleDC(screen);
    BITMAPINFO info = {};
    auto &b = info.bmiHeader;
    b.biSize = sizeof(b);
    b.biWidth = w;
    b.biHeight = -h;
    b.biPlanes = 1;
    b.biBitCount = 32;
    void *bits = NULL;
    HBITMAP hb = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &bits, NULL, 0);
    if (bits && hb) {
        HGDIOBJ prev = SelectObject(dc, hb);
        {
            Bitmap bmp(w, h, 4 * w, PixelFormat32bppPARGB, (BYTE *)bits);
            Graphics g(&bmp);
            g.Clear(Color(0u));
            Painter p(g, zoom);
            // A barely opaque hit surface permits dragging between digits on layered windows.
            p.rect(24, 8, 394, 154, 12, 0x01000000);
            clockView(p, v, widgetHover);
            g.Flush(FlushIntentionSync);
        }
        BLENDFUNCTION blend = {AC_SRC_OVER, 0, 255, AC_SRC_ALPHA};
        POINT dst = {x, y}, src = {};
        SIZE sz = {w, h};
        UpdateLayeredWindow(widget, screen, &dst, &sz, dc, &src, 0, &blend, ULW_ALPHA);
        SelectObject(dc, prev);
    }
    if (hb)
        DeleteObject(hb);
    DeleteDC(dc);
    ReleaseDC(NULL, screen);
}
// Leave the clock beneath normal applications, without parenting it to Explorer.
static HWND aboveDesktop() {
    HWND fallback = HWND_BOTTOM;
    for (HWND h = GetTopWindow(NULL); h; h = GetWindow(h, GW_HWNDNEXT)) {
        wchar_t name[64] = {};
        GetClassNameW(h, name, 64);
        if ((!wcscmp(name, L"Progman") || !wcscmp(name, L"WorkerW")) && IsWindowVisible(h) &&
            FindWindowExW(h, NULL, L"SHELLDLL_DefView", NULL)) {
            HWND prev = GetWindow(h, GW_HWNDPREV);
            if (prev == widget)
                prev = GetWindow(widget, GW_HWNDPREV);
            return prev ? prev : HWND_TOP;
        }
    }
    return fallback;
}
static void showClock() {
    if (v.o.widget) {
        tick();
        drawWidget(true);
        SetWindowPos(widget, aboveDesktop(), 0, 0, 0, 0,
                     SWP_SHOWWINDOW | SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    } else
        ShowWindow(widget, SW_HIDE);
}
static void updateTimer() {
    SetTimer(mainWnd, 1, v.timer.end ? 250 : 1000, NULL);
}
static void resetTimer() {
    v.timer.reset(v.o.minutes);
    updateTimer();
    drawWidget();
    paint();
}
static bool onTimer(LPARAM l) {
    float x = GET_X_LPARAM(l) / zoom, y = GET_Y_LPARAM(l) / zoom;
    return x >= 114 && x <= 328 && y >= 173 && y <= 215;
}
static void raisePanel() {
    ShowWindow(mainWnd, SW_RESTORE);
    SetForegroundWindow(mainWnd);
}
static LRESULT CALLBACK clockProc(HWND h, UINT msg, WPARAM wp, LPARAM lp) {
    switch (msg) {
    case WM_MOUSEACTIVATE:
        return MA_NOACTIVATE;
    case WM_SETCURSOR: {
        POINT q;
        GetCursorPos(&q);
        ScreenToClient(h, &q);
        SetCursor(LoadCursorW(NULL, onTimer(MAKELPARAM(q.x, q.y)) ? IDC_HAND : IDC_SIZEALL));
        return TRUE;
    }
    case WM_MOUSEMOVE: {
        bool hover = onTimer(lp);
        if (widgetHover != hover) {
            widgetHover = hover;
            drawWidget();
            TRACKMOUSEEVENT t = {sizeof(t), TME_LEAVE, h, 0};
            TrackMouseEvent(&t);
        }
        return 0;
    }
    case WM_MOUSELEAVE:
        widgetHover = false;
        drawWidget();
        return 0;
    case WM_LBUTTONDOWN:
        if (onTimer(lp)) {
            v.timer.toggle(GetTickCount64(), v.o.minutes);
            updateTimer();
            drawWidget();
            paint();
        } else {
            ReleaseCapture();
            SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION, lp);
            RECT r = {};
            GetWindowRect(h, &r);
            num(L"left", r.left);
            num(L"upper", r.top);
            SetWindowPos(h, aboveDesktop(), 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE);
        }
        return 0;
    case WM_RBUTTONUP: {
        HMENU m = CreatePopupMenu();
        AppendMenuW(m, MF_STRING, 10, L"Mở Lưu Ly");
        AppendMenuW(m, MF_SEPARATOR, 0, NULL);
        const wchar_t *labels[] = {L"15 phút", L"25 phút", L"50 phút"};
        for (int i = 0; i < 3; i++)
            AppendMenuW(m, MF_STRING | (v.o.minutes == i ? MF_CHECKED : 0), i + 1, labels[i]);
        AppendMenuW(m, MF_STRING, 4, L"Đặt lại bộ đếm");
        AppendMenuW(m, MF_STRING, 5, L"Đưa về giữa");
        AppendMenuW(m, MF_STRING, 6, L"Ẩn đồng hồ");
        POINT q;
        GetCursorPos(&q);
        SetForegroundWindow(h);
        int id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, q.x, q.y, 0, h, NULL);
        DestroyMenu(m);
        if (id == 10)
            raisePanel();
        else if (id == 6) {
            v.o.widget = 0;
            showClock();
            save();
            paint();
        } else if (id == 5) {
            put(L"left", NULL);
            put(L"upper", NULL);
            drawWidget(true);
        } else if (id >= 1 && id <= 4) {
            if (id < 4)
                v.o.minutes = id - 1;
            save();
            resetTimer();
        }
        return 0;
    }
    case WM_CLOSE:
        v.o.widget = 0;
        showClock();
        save();
        paint();
        return 0;
    }
    return DefWindowProcW(h, msg, wp, lp);
}
static void motion() {
    BOOL on = TRUE;
    SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, &on, 0);
    anim = on && v.o.theme != 3 && v.o.tools[28];
    if (!anim) {
        if (ticking && mainWnd)
            KillTimer(mainWnd, 2);
        ticking = false;
        advanceHover(v, 0, false);
        paint();
    }
}
#include "upgrade.h"
#include "updates.h"
static void act(int id) {
    if (id == UPDATE_APP) {
        updates::click();
        return;
    }
    if (id == PAGE_QUICK || id == PAGE_STYLE || id == PAGE_DOCK || id == MINIATURE) {
        v.quick = id == PAGE_QUICK;
        v.controls = id == PAGE_DOCK || id == MINIATURE;
        save();
        v.focus = 0;
        v.n = 0;
        paint();
        return;
    }
    if (id == RESET_SECTION && !v.busy && !v.mode) {
        const Options defaults{};
        for (int i : sections[v.section])
            v.o.tools[i] = defaults.tools[i];
        if (v.section == 0)
            v.o.tools[40] = defaults.tools[40];
        if (v.section == 2)
            v.o.tools[41] = defaults.tools[41];
        motion();
        save();
        paint();
        return;
    }
    if (id >= SECTION_FIRST && id <= SECTION_LAST) {
        v.section = id - SECTION_FIRST;
        save();
        v.focus = id;
        v.n = 0;
        paint();
        return;
    }
    if (id >= PANEL_CLEAR && id <= PANEL_OPAQUE && !v.busy) {
        v.panelTint = id - PANEL_CLEAR;
        num(L"panelTint", v.panelTint);
        paint();
        return;
    }
    if (id == OPEN_TRANSPARENCY) {
        ShellExecuteW(mainWnd, L"open", L"ms-settings:colors", NULL, NULL, SW_SHOWNORMAL);
        return;
    }
    if (id == OPEN_WINDOWS) {
        ShellExecuteW(mainWnd, L"open", L"ms-settings:taskbar", NULL, NULL, SW_SHOWNORMAL);
        return;
    }
    if (id >= PREF_FIRST && id <= PREF_LABEL && !v.busy && !v.mode) {
        v.o.tools[id - PREF_FIRST] ^= 1;
        motion();
        save();
        paint();
        return;
    }
    if (id == MINIMIZE) {
        ShowWindow(mainWnd, SW_MINIMIZE);
        return;
    }
    if (id == QUIT_ALL) {
        PostMessageW(mainWnd, QUIT_ALL_MSG, 0, 0);
        return;
    }
    if (id == EXIT_APP) {
        SendMessageW(mainWnd, WM_CLOSE, 0, 0);
        return;
    }
    if (id == FULL) {
        wchar_t url[MAX_PATH];
        swprintf(url, MAX_PATH, L"%ls\\Xem-truoc.html", root);
        if ((INT_PTR)ShellExecuteW(mainWnd, L"open", url, NULL, NULL, SW_SHOWNORMAL) <= 32)
            alert(L"Hãy mở Xem-truoc.html trong Edge hoặc Chrome.");
        return;
    }
    if (v.busy)
        return;
    if (id == CLOCK) {
        v.o.widget ^= 1;
        showClock();
    } else if (id == WALLPAPER) {
        wallpaper();
        return;
    } else if (id == SETTINGS && v.mode) {
        // Use the running dock's Call::Show protocol directly (shell/src/win.rs).
        // A second smooth.exe can take over when Quit arrives during activation.
        HWND host = owned();
        DWORD pid = 0;
        UINT message = RegisterWindowMessageW(L"SmoothShellCall");
        if (host && message && GetWindowThreadProcessId(host, &pid) && pid) {
            AllowSetForegroundWindow(pid);
            if (PostMessageW(host, message, 1, 0)) {
                // Leave a single frosted surface, using the normal tray fallback.
                SendMessageW(mainWnd, WM_CLOSE, 0, 0);
                return;
            }
        }
        alert(L"Chưa mở được Cài đặt dock. Hãy kiểm tra dock có đang chạy không.");
        return;
    } else if (id == STOP_DOCK) {
        dock(0);
        return;
    } else if (v.mode)
        return;
    else if (id == TRY_DOCK || id == APPLY_DOCK) {
        dock(id == TRY_DOCK ? 1 : 2);
        return;
    } else if (id >= THEME1 && id <= THEME4) {
        v.o.theme = id - THEME1;
        if (!v.o.theme) v.panelTint = 1;
        presetChosen = true;
        motion();
        drawWidget();
    } else if (id >= SMALL && id <= LARGE) {
        v.o.size = id - SMALL;
        v.o.customIconSize = 0;
        num(L"sizePending", 1);
    } else if (id >= ANCHOR_LEFT && id <= ANCHOR_RIGHT)
        v.o.align = id == ANCHOR_LEFT ? 1 : id == ANCHOR_RIGHT ? 2 : 0;
    else if (id >= ABOVE && id <= RIGHT_EDGE)
        v.o.top = id == ABOVE ? 1 : id == BELOW ? 0 : id == LEFT_EDGE ? 2 : 3;
    else if (id == MAGNIFY && v.o.theme != 3)
        v.o.zoom ^= 1;
    else if (id >= HIDE_NEVER && id <= HIDE_ALWAYS)
        v.o.autohide = id == HIDE_COVERED ? 2 : id == HIDE_ALWAYS ? 1 : 0;
    save();
    paint();
}
static void beginMotion() {
    if (ticking)
        return;
    lastFrame = frameTime();
    ticking = SetTimer(mainWnd, 2, 16, NULL) != 0;
}
static void hover(int id) {
    if (v.hot == id)
        return;
    v.hot = id;
    if (anim) {
        beginMotion();
    } else {
        for (int i = 1; i < CMD_MAX; i++)
            v.alpha[i] = (i == id && id != MINIATURE);
        paint();
    }
}
static void sizePanel(HWND h, UINT dpi, int left, int top) {
    RECT a = work();
    scale = fminf(dpi / 96.f, fminf((a.bottom - a.top - 16.f) / HEIGHT, (a.right - a.left - 16.f) / WIDTH));
    if (scale < .3f)
        scale = .3f;
    int w = (int)ceilf(WIDTH * scale), height = (int)ceilf(HEIGHT * scale);
    if (left == -99999) {
        left = (a.left + a.right - w) / 2;
        top = (a.top + a.bottom - height) / 2;
    }
    SetWindowPos(h, NULL, left, top, w, height, SWP_NOACTIVATE | SWP_NOZORDER);
}
static bool trayIcon(HWND h, bool remove = false) {
    NOTIFYICONDATAW data = {};
    data.cbSize = sizeof(data);
    data.hWnd = h;
    data.uID = 1;
    data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    data.uCallbackMessage = TRAY_EVENT;
    data.hIcon = icon;
    wcscpy(data.szTip, L"Lưu Ly 3.6.4 • Nhấn để mở, chuột phải để thoát");
    if (remove) {
        Shell_NotifyIconW(NIM_DELETE, &data);
        return trayReady = false;
    }
    if (trayReady && Shell_NotifyIconW(NIM_MODIFY, &data))
        return true;
    trayReady = Shell_NotifyIconW(NIM_ADD, &data) != FALSE;
    return trayReady;
}
static void trayMenu(HWND h) {
    HMENU menu = CreatePopupMenu();
    if (!menu) {
        raisePanel();
        return;
    }
    AppendMenuW(menu, MF_STRING, 1, L"Mở Lưu Ly");
    if (v.mode && !v.busy)
        AppendMenuW(menu, MF_STRING, 2, L"Cài đặt dock");
    AppendMenuW(menu, MF_STRING, 4, v.updateReady ? L"Xem bản cập nhật" : L"Kiểm tra cập nhật");
    AppendMenuW(menu, MF_STRING | (get(L"dailyUpdate",0) ? MF_CHECKED : 0), 5, L"Tự kiểm tra mỗi ngày");
    AppendMenuW(menu, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(menu, MF_STRING, 3, L"Thoát hẳn");
    SetMenuDefaultItem(menu, 1, FALSE);
    POINT point = {};
    GetCursorPos(&point);
    SetForegroundWindow(h);
    int choice =
        TrackPopupMenu(menu, TPM_RIGHTBUTTON | TPM_NONOTIFY | TPM_RETURNCMD, point.x, point.y, 0, h, nullptr);
    DestroyMenu(menu);
    PostMessageW(h, WM_NULL, 0, 0);
    if (choice == 1)
        raisePanel();
    else if (choice == 2)
        act(SETTINGS);
    else if (choice == 3)
        PostMessageW(h, QUIT_ALL_MSG, 0, 0);
    else if (choice == 4)
        updates::show();
    else if (choice == 5) {
        num(L"dailyUpdate", !get(L"dailyUpdate", 0));
        updates::daily();
    }
}

// Only honor a background launch for this user's explicit login command.
static bool loginEnabled() {
    wchar_t command[320] = {}, path[MAX_PATH] = {}, expected[320] = {};
    DWORD size = sizeof(command), n = GetModuleFileNameW(nullptr, path, MAX_PATH);
    if (!n || n >= MAX_PATH)
        return false;
    if (RegGetValueW(HKEY_CURRENT_USER, L"Software\\Microsoft\\Windows\\CurrentVersion\\Run", L"LuuLyDesktop",
                     RRF_RT_REG_SZ, nullptr, command, &size) != ERROR_SUCCESS)
        return false;
    swprintf(expected, 320, L"\"%ls\" --background", path);
    return !_wcsicmp(expected, command);
}
static LRESULT CALLBACK proc(HWND h, UINT msg, WPARAM wp, LPARAM lp) {
    if (trayReset && msg == trayReset && mainWnd == h) {
        trayReady = false;
        if (!trayIcon(h) && !IsWindowVisible(h))
            raisePanel();
        return 0;
    }
    auto hit = [&]() { return v.at(GET_X_LPARAM(lp) / scale, GET_Y_LPARAM(lp) / scale); };
    switch (msg) {
    case updates::requested:
        updates::show();
        return 0;
    case upgrade::migrated:
        if (wp && !closing)
            alert(L"Đã mở Lưu Ly mới. Một số lối tắt hoặc mục khởi động chưa cập nhật được. "
                  L"Hãy giữ thư mục cũ và thử mở lại bản mới.");
        return 0;
    case WM_ERASEBKGND:
        return 1;
    case WM_PAINT: {
        if (!wall) {
            ValidateRect(h, NULL);
            return 0;
        }
        PAINTSTRUCT ps;
        HDC dc = BeginPaint(h, &ps);
        renderPanel(h, dc);
        EndPaint(h, &ps);
        return 0;
    }
    case WM_DPICHANGED: {
        RECT *r = (RECT *)lp;
        sizePanel(h, LOWORD(wp), r->left, r->top);
        paint();
        return 0;
    }
    case WM_SETTINGCHANGE:
    case WM_THEMECHANGED:
    case WM_DWMCOMPOSITIONCHANGED:
        backdropMode=-1;
        v.transparency = windowsTransparency();
        motion();
        paint();
        if (wp == SPI_SETWORKAREA)
            drawWidget(true);
        return 0;
    case WM_DISPLAYCHANGE:
        paint();
        sizePanel(h, GetDpiForWindow(h), -99999, 0);
        drawWidget(true);
        return 0;
    case WM_MOUSEMOVE: {
        int id = hit();
        if (id == MINIATURE && anim) {
            v.target = GET_X_LPARAM(lp) / scale;
            if (v.hot != id && v.alpha[MINIATURE] < .025f)
                v.cursor = v.target;
            if (fabsf(v.cursor - v.target) > .05f)
                beginMotion();
        }
        if (id != v.hot) {
            hover(id);
            TRACKMOUSEEVENT t = {sizeof(t), TME_LEAVE, h, 0};
            TrackMouseEvent(&t);
        }
        SetCursor(LoadCursorW(NULL, id ? IDC_HAND : IDC_ARROW));
        return 0;
    }
    case WM_MOUSELEAVE:
        hover(0);
        return 0;
    case WM_LBUTTONDOWN: {
        int id = hit();
        v.focus = 0;
        if (id) {
            v.pressed = id;
            SetCapture(h);
            paint();
        } else if (GET_Y_LPARAM(lp) / scale < 58) {
            ReleaseCapture();
            SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION, lp);
        }
        return 0;
    }
    case WM_LBUTTONUP: {
        int id = v.pressed;
        v.pressed = 0;
        ReleaseCapture();
        paint();
        if (id && hit() == id)
            act(id);
        return 0;
    }
    case WM_CAPTURECHANGED:
        v.pressed = 0;
        paint();
        return 0;
    case WM_KEYDOWN:
        if (wp == VK_TAB && GetKeyState(VK_CONTROL) < 0) {
            v.cyclePage(GetKeyState(VK_SHIFT) < 0);
            save();
            paint();
        } else if (wp == VK_TAB) {
            v.tab(GetKeyState(VK_SHIFT) < 0 ? -1 : 1);
            paint();
        } else if (wp == VK_ESCAPE)
            ShowWindow(h, SW_MINIMIZE);
        else if (wp == VK_F1)
            act(FULL);
        else if ((wp == VK_RETURN || wp == VK_SPACE) && v.focus && !(lp & (1 << 30)))
            act(v.focus);
        return 0;
    case WM_TIMER:
        if (wp == updates::pollTimer) {
            updates::poll();
            return 0;
        }
        if (wp == updates::dailyTimer) {
            updates::daily();
            return 0;
        }
        if (wp == 1) {
            if (tick()) {
                drawWidget();
                if (IsWindowVisible(h) && !IsIconic(h))
                    paint();
                if (!v.timer.end)
                    updateTimer();
            }
            if (!v.busy && v.mode && !owned())
                mode(0);
            else if (!v.busy && !v.mode && owned())
                mode(clamp(get(L"mode", 1), 1, 2));
        } else if (wp == 2) {
            const double now = frameTime();
            bool keep = advanceHover(v, now - lastFrame, anim);
            lastFrame = now;
            if (!keep) {
                KillTimer(h, 2);
                ticking = false;
            }
            if (!IsIconic(h) && IsWindowVisible(h)) InvalidateRect(h,nullptr,FALSE);
        } else if (wp == 4 && v.busy)
            pollDock();
        return 0;
    case TRAY_EVENT:
        if (wp == 1 && lp == WM_LBUTTONUP)
            raisePanel();
        if (wp == 1 && lp == WM_RBUTTONUP)
            trayMenu(h);
        return 0;
    case WM_CLOSE:
        if (!closing)
            ShowWindow(h, trayIcon(h) ? SW_HIDE : SW_MINIMIZE);
        return 0;
    case WM_QUERYENDSESSION:
        if (v.mode && !v.busy)
            syncChoices();
        return TRUE;
    case WM_ENDSESSION:
        if (wp)
            trayIcon(h, true);
        break;
    case QUIT_ALL_MSG:
        if (v.busy) {
            closing = true;
            return 0;
        }
        if (owned()) {
            closing = true;
            dock(0);
            return 0;
        }
        DestroyWindow(h);
        return 0;
    case WM_DESTROY:
        trayIcon(h, true);
        if (widget)
            DestroyWindow(widget);
        PostQuitMessage(0);
        return 0;
    }
    return DefWindowProcW(h, msg, wp, lp);
}
static int recovery() {
    if (!initPaths())
        return 1;
    if (!confirm(
            L"Dừng dock Lưu Ly và yêu cầu Windows hiện lại thanh tác vụ Windows? Hình nền sẽ giữ nguyên."))
        return 1;
    for (const wchar_t *arg = L"--quit";; arg = L"--restore") {
        HANDLE child = smooth(arg);
        if (!child)
            return 1;
        bool complete = WaitForSingleObject(child, 15000) == WAIT_OBJECT_0;
        CloseHandle(child);
        if (!complete || owned()) {
            alert(L"Dock chưa thoát. Hãy lưu công việc và khởi động lại Windows nếu cần.");
            return 1;
        }
        if (!wcscmp(arg, L"--restore"))
            break;
    }
    alert(L"Đã gửi lệnh khôi phục. Kiểm tra lại thanh tác vụ Windows.");
    return 0;
}
// Explicit, non-interactive GDI+ smoke test. Does not load or save user settings.
// Exercise the same BGRA surface and UpdateLayeredWindow call as the controller.
// The fixture has no tray, global hooks, data directory or external windows.
static int checkMaterial(HINSTANCE hi, bool exportImages) {
    HWND wnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        L"STATIC", L"LuuLy material QA", WS_POPUP, 0,0,WIDTH,HEIGHT,nullptr,nullptr,hi,nullptr);
    if (!wnd) return 51;
    View test{};
    test.o.top=3;
    test.o.widget=1;
    test.mode=1;
    PanelSurface buffer;
    const CLSID png = {0x557cf406,0x1a04,0x11d3,{0x9a,0x73,0x00,0x00,0xf8,0x1e,0xf3,0x2e}};
    int status=0;
    const float levels[] = {1.f,1.25f,1.5f,2.f};
    for (float k : levels) {
        int last = 0;
        for (int level = 0; level < 4; level++) {
            test.transparency = level != 3;
            test.panelTint = level % 3;
            if (!buffer.render(test,k,(int)ceilf(WIDTH*k),(int)ceilf(HEIGHT*k)) || !buffer.present(wnd)) {
                status=52; break;
            }
            Color material, content;
            if (buffer.image->GetPixel(int(11*k),int(300*k),&material)!=Ok ||
                buffer.image->GetPixel(int(288*k),int(635*k),&content)!=Ok) { status=53;break; }
            int a=material.GetA();
            if (a == 0 || (level < 3 && a <= last) || (level >= 2 && a!=255) ||
                (level<2 && a>=245) || content.GetA()<245) { status=54;break; }
            last=a;
            if (level < 3 && test.at(320 + 79 * level,492) != PANEL_CLEAR+level) {status=55;break;}
            if (level == 3 && test.at(420,492)!=OPEN_TRANSPARENCY) {status=56;break;}
            if (exportImages && level < 3 && k==1.25f) {
                wchar_t path[64]={};
                swprintf(path,64,L"panel-%d.png",level);
                if (buffer.image->Save(path,&png,nullptr)!=Ok) {status=57;break;}
            }
        }
        if (status) break;
    }
    buffer.reset();
    DestroyWindow(wnd);
    return status;
}
static int checkPanel(HINSTANCE hi, bool exportImages) {
    wchar_t path[MAX_PATH] = {};
    DWORD n = GetModuleFileNameW(NULL, path, MAX_PATH);
    if (!n || n >= MAX_PATH - 25)
        return 21;
    wchar_t *end = wcsrchr(path, L'\\');
    if (!end)
        return 21;
    wcscpy(end + 1, L"Art\\Alpenglow.png");
    icon = LoadIconW(hi, MAKEINTRESOURCEW(101));
    Bitmap image(path);
    if (image.GetLastStatus() != Ok || !icon)
        return 22;
    wall = &image;
    View test{};
    test.controls = true;
    float scales[] = {1.f, 1.25f, 1.5f, 2.f};
    for (float k : scales) {
        Bitmap canvas((INT)ceilf(WIDTH * k), (INT)ceilf(HEIGHT * k), PixelFormat32bppPARGB);
        if (canvas.GetLastStatus() != Ok)
            return 23;
        test.quick = true;
        {
            Graphics g(&canvas);
            Painter painter(g, k);
            panel(painter, test);
            g.Flush(FlushIntentionSync);
        }
        if (test.at(205, 348) != HIDE_NEVER || test.at(330, 348) != HIDE_COVERED ||
            test.at(460, 348) != HIDE_ALWAYS || test.at(490, 400) != RIGHT_EDGE)
            return 28;
        for (int j = 0; j < 2; ++j)
            if (test.at(60 + 254 * j, 504) != PREF_FIRST + quickPrefs[j])
                return 29;
        if (test.at(225,454) != ANCHOR_LEFT || test.at(462,454) != ANCHOR_RIGHT) return 30;
        test.quick = false;
        for (int t = 0; t < 4; t++) {
            test.section = t;
            test.o.theme = t;
            {
                Graphics g(&canvas);
                g.Clear(Color(0u));
                Painter painter(g, k);
                panel(painter, test);
                g.Flush(FlushIntentionSync);
            }
            Color corner;
            if (canvas.GetPixel(int(10*k), int(320*k), &corner) != Ok || (t == 0 ? (corner.GetA()==0 || corner.GetA()>=255) : corner.GetA()!=255))
                return 24;
            for (int j = 0; j < 10; ++j) {
                const int id = test.at(60 + 254 * (j % 2), 352 + 42 * (j / 2));
                if (id != PREF_FIRST + sections[t][j])
                    return 25;
            }
            if ((t == 0 || t == 2) && test.at(235, 555) != PREF_FIRST + (t == 0 ? 40 : 41))
                return 27;
            if (test.at(46, 555) != RESET_SECTION)
                return 26;
        }
    }
    int material = checkMaterial(hi, exportImages);
    wall = nullptr;
    return material;
}
// Disposable shell interaction test for the sandbox. Never attach to a
// running LuuLy instance, edit a profile or start an external dock.
static int checkTray(HINSTANCE hi) {
    WNDCLASSW wc = {};
    wc.hInstance = hi;
    wc.lpszClassName = L"LuuLyDesk.TrayCheck";
    wc.lpfnWndProc = proc;
    icon = wc.hIcon = LoadIconW(hi, MAKEINTRESOURCEW(101));
    if (!icon || !RegisterClassW(&wc))
        return 41;
    mainWnd = CreateWindowExW(WS_EX_TOOLWINDOW, wc.lpszClassName, title, WS_POPUP, 0, 0, 60, 40, NULL, NULL,
                              hi, NULL);
    if (!mainWnd)
        return 42;
    int rc = 0;
    if (!trayIcon(mainWnd))
        rc = 43;
    if (!rc) {
        ShowWindow(mainWnd, SW_SHOWNOACTIVATE);
        for (int i = 0; i < 3; i++) {
            SendMessageW(mainWnd, WM_CLOSE, 0, 0);
            if (!IsWindow(mainWnd) || IsWindowVisible(mainWnd) || !trayReady) {
                rc = 44;
                break;
            }
            SendMessageW(mainWnd, TRAY_EVENT, 1, WM_LBUTTONUP);
            if (!IsWindowVisible(mainWnd) || IsIconic(mainWnd)) {
                rc = 45;
                break;
            }
        }
    }
    DestroyWindow(mainWnd);
    return trayReady ? 46 : rc;
}
int WINAPI wWinMain(HINSTANCE hi, HINSTANCE, PWSTR args, int) {
    inst = hi;
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    bool trayTest = args && !wcscmp(args, L"--check-tray");
    bool exportImages = args && !wcscmp(args,L"--check-glass");
    if (trayTest || exportImages || (args && !wcscmp(args, L"--check-ui"))) {
        ULONG_PTR token = 0;
        GdiplusStartupInput startup;
        if (GdiplusStartup(&token, &startup, NULL) != Ok)
            return 20;
        const int rc = trayTest ? checkTray(hi) : checkPanel(hi, exportImages);
        delete previewCache;
        GdiplusShutdown(token);
        return rc;
    }
    if (args && !wcscmp(args, L"--restore"))
        return recovery();
    if (args && !wcscmp(args, L"--quit")) {
        HWND old = FindWindowW(windowClass, NULL);
        return old && !PostMessageW(old, QUIT_ALL_MSG, 0, 0) ? 1 : 0;
    }
    const bool background = args && !wcscmp(args, L"--background");
    if (background && !loginEnabled()) return 0;
    const bool foreground = !args || !*args;
    // The transfer mutex covers the gap between the old process releasing
    // its instance mutex and the new one creating its first visible window.
    upgrade::Handle transfer(CreateMutexW(nullptr,FALSE,L"Local\\LuuLyDesktop-Handoff-1"));
    if (!transfer.value || GetLastError()==ERROR_ALREADY_EXISTS) return 0;
    if (!locateFiles() || !GetModuleFileNameW(nullptr,upgrade::state.target,MAX_PATH)) {
        alert(L"Hãy giải nén đầy đủ vào thư mục có đường dẫn ngắn.");
        return 1;
    }
    upgrade::state.version=upgrade::versionOf(upgrade::state.target);
    if (!upgrade::state.version) {
        alert(L"Hãy giữ tên LuuLy.exe và mở từ thư mục đã giải nén trên ổ đĩa cục bộ.");
        return 1;
    }
    // Verify the new package before sending any request to a running copy.
    upgrade::Handle engineLock(verifyEngine());
    if (!engineLock.value) {
        alert(L"Thiếu hoặc sai phiên bản Engine\\smooth.exe. Hãy giải nén lại toàn bộ gói mới.");
        return 1;
    }
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED);
    ULONG_PTR gdip = 0;
    GdiplusStartupInput in;
    if (GdiplusStartup(&gdip, &in, NULL) != Ok) return 1;
    wall = new Bitmap(photo);
    if (!wall || wall->GetLastStatus() != Ok) {
        alert(L"Không đọc được Art\\Alpenglow.png. Hãy giải nén toàn bộ gói.");
        return 1;
    }
    upgrade::Handle single;
    upgrade::Result action=upgrade::handoff(single,foreground);
    if (action!=upgrade::Result::Start) {
        delete wall;
        GdiplusShutdown(gdip);
        CoUninitialize();
        if (action==upgrade::Result::Existing) return 0;
        alert(L"Chưa thể chuyển phiên Lưu Ly. Hãy chọn Thoát hẳn ở bản đang chạy, "
              L"sau đó mở lại bản mới bằng cùng tài khoản Windows.");
        return 1;
    }
    // Read the profile only after the previous controller has finished saving.
    if (!initPaths()) {
        alert(L"Không mở được thư mục cài đặt của Lưu Ly.");
        return 1;
    }
    engineLock.reset();
    WNDCLASSW wc = {};
    wc.hInstance = inst;
    wc.lpfnWndProc = proc;
    wc.hCursor = LoadCursorW(NULL, IDC_ARROW);
    icon = LoadIconW(inst, MAKEINTRESOURCEW(101));
    wc.hIcon = icon;
    wc.lpszClassName = windowClass;
    if (!RegisterClassW(&wc))
        return 1;
    wc.lpszClassName = L"LuuLyClock.V1";
    wc.lpfnWndProc = clockProc;
    if (!RegisterClassW(&wc))
        return 1;
    mainWnd = CreateWindowExW(WS_EX_APPWINDOW | WS_EX_LAYERED, windowClass, title, WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU, 0,
                              0, WIDTH, HEIGHT, NULL, NULL, hi, NULL);
    widget = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, wc.lpszClassName,
                             L"Đồng hồ Lưu Ly", WS_POPUP, 0, 0, 1, 1, NULL, NULL, hi, NULL);
    if (!mainWnd || !widget) {
        alert(L"Không tạo được cửa sổ Lưu Ly.");
        return 1;
    }
    int round = 2, dark = 1;
    DwmSetWindowAttribute(mainWnd, 33, &round, 4);
    DwmSetWindowAttribute(mainWnd, 20, &dark, 4);
    sizePanel(mainWnd, GetDpiForWindow(mainWnd), -99999, 0);
    motion();
    tick();
    showClock();
    if (owned())
        mode(clamp(get(L"mode", 1), 1, 2));
    trayReset = RegisterWindowMessageW(L"TaskbarCreated");
    bool hidden = trayIcon(mainWnd) && background && get(L"notice3", 0);
    if (upgrade::state.resumeDock && !v.mode && get(L"notice3",0))
        dock(clamp(get(L"mode",1),1,2),true);
    if (hidden && !v.mode) {
        dock(clamp(get(L"mode", 1), 1, 2), true);
        if (!v.busy && !v.mode)
            hidden = false;
    }
    renderPanel(mainWnd, nullptr);
    if (!hidden) {
        ShowWindow(mainWnd, SW_SHOWNORMAL);
        UpdateWindow(mainWnd);
    }
    if (foreground) upgrade::afterOpen(mainWnd);
    transfer.reset();
    SetTimer(mainWnd, updates::dailyTimer, 15000, nullptr);
    updateTimer();
    MSG m;
    while (GetMessageW(&m, NULL, 0, 0) > 0) {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    updates::stop();
    upgrade::finish();
    resting.reset();
    surface.reset();
    delete previewCache;
    delete wall;
    GdiplusShutdown(gdip);
    CoUninitialize();
    return 0;
}
