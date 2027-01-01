#pragma once
#include "model.h"
#include <math.h>
static const int WIDTH = 544, HEIGHT = 674, WWIDGET = 442, HWIDGET = 228;
enum Act {
    NONE,
    MINIMIZE,
    EXIT_APP,
    QUIT_ALL,
    FULL,
    THEME1,
    THEME2,
    THEME3,
    THEME4,
    SMALL,
    MEDIUM,
    LARGE,
    ANCHOR_LEFT,
    ANCHOR_CENTER,
    ANCHOR_RIGHT,
    ABOVE,
    BELOW,
    LEFT_EDGE,
    RIGHT_EDGE,
    MAGNIFY,
    HIDE_NEVER,
    HIDE_COVERED,
    HIDE_ALWAYS,
    CLOCK,
    WALLPAPER,
    TRY_DOCK,
    APPLY_DOCK,
    STOP_DOCK,
    SETTINGS,
    ACTIVE_CLOCK,
    PAGE_QUICK,
    PAGE_STYLE,
    PAGE_DOCK,
    MINIATURE,
    OPEN_WINDOWS,
    PREF_FIRST,
    PREF_LABEL = PREF_FIRST + PREF_COUNT - 1,
    SECTION_FIRST,
    SECTION_LAST = SECTION_FIRST + 3,
    RESET_SECTION,
    PANEL_CLEAR, PANEL_SOFT, PANEL_OPAQUE,
    OPEN_TRANSPARENCY,
    UPDATE_APP,
    CMD_MAX
};
struct RectHit {
    int id;
    float x, y, w, h, radius = 0;
    bool inside(float a, float b) const {
        return a >= x && a < x + w && b >= y && b < y + h;
    }
};
struct View {
    Options o;
    bool quick = false, controls = false;
    int panelTint = 1;
    bool transparency = true;
    int section = 0;
    float cursor = 0, target = 0;
    Focus timer;
    bool wall = false, busy = false;
    int mode = 0, hot = 0, focus = 0, pressed = 0, n = 0;
    float alpha[CMD_MAX] = {};
    RectHit hit[CMD_MAX];
    wchar_t compact[12] = L"29/12", hour[12] = L"10:08", date[80] = L"THỨ BA    ·    29 THÁNG 12",
            shortDate[60] = L"Thứ Ba, 29 tháng 12";
    const wchar_t *status = nullptr;
    const wchar_t *updateStatus = nullptr;
    const wchar_t *updateButton = L"Cập nhật";
    bool updateReady = false, updating = false;
    int at(float x, float y) const {
        for (int i = n - 1; i >= 0; --i)
            if (hit[i].inside(x, y))
                return hit[i].id;
        return 0;
    }
    void cyclePage(bool reverse) {
        const int next = ((quick ? 0 : controls ? 2 : 1) + (reverse ? 2 : 1)) % 3;
        quick = next == 0;
        controls = next == 2;
        focus = PAGE_QUICK + next;
        n = 0;
    }
    void tab(int delta) {
        if (!n)
            return;
        int i = 0;
        while (i < n && hit[i].id != focus)
            i++;
        focus = hit[i == n ? (delta > 0 ? 0 : n - 1) : (i + delta + n) % n].id;
    }
};
// Advance in elapsed milliseconds. Snap on completion and stop the repaint timer.
static bool advanceHover(View &view, double ms, bool motion) {
    bool keep = false;
    float dt = fminf(350.f, fmaxf(0.f, float(ms)));
    float weight = motion ? 1.f - expf(-dt / 55.f) : 1.f;
    if (view.hot == MINIATURE && motion) {
        view.cursor += (view.target - view.cursor) * (1.f - expf(-dt / 25.f));
        if (fabsf(view.target - view.cursor) < .07f)
            view.cursor = view.target;
        else
            keep = true;
    }
    for (int j = 1; j < CMD_MAX; ++j) {
        float to = view.hot == j && (j != MINIATURE || motion) ? 1.f : 0.f;
        if (view.alpha[j] == to)
            continue;
        view.alpha[j] += (to - view.alpha[j]) * weight;
        if (fabsf(to - view.alpha[j]) < .01f)
            view.alpha[j] = to;
        else
            keep = true;
    }
    return keep;
}
using U = unsigned;
static const U white = 0xfff6f7ff, dim = 0xffafb5cd, muted = 0xff9399b3, ink = 0xff111321, boxBg = 0xff1c1e2c;
static U withAlpha(U c, int a) {
    return (c & 0xffffff) | ((U)a << 24);
}
static U mix(U a, U b, float v) {
    U u = 0;
    for (int k = 0; k < 32; k += 8)
        u |= U(((a >> k) & 255) * (1 - v) + ((b >> k) & 255) * v + .5f) << k;
    return u;
}
// The production painter uses GDI+ surfaces. Coordinates here are DIPs.
template <class Painter> void panel(Painter &p, View &v) {
    const Preset &t = themes[v.o.theme];
    U c = t.accent;
    bool edit = !v.busy && !v.mode;
    v.n = 0;
    auto reg = [&](int id, float x, float y, float w, float h, float r, bool enabled = true) {
        if (!enabled)
            return;
        v.hit[v.n++] = {id, x, y, w, h, r};
        if (v.alpha[id] > .005f)
            p.rect(x, y, w, h, r, withAlpha(white, (int)(v.alpha[id] * 23)));
        if (v.pressed == id)
            p.rect(x, y, w, h, r, 0x25121626);
        if (v.focus == id)
            p.rect(x - 2, y - 2, w + 4, h + 4, r + 2, 0, c, 1.5f);
    };
    // Only the material is translucent. Foreground text and controls
    // retain their original opacity and independent hit regions.
    const bool liquid = v.o.theme == 0 && v.transparency && v.panelTint != 2;
    const U boxBg = liquid ? 0x76121c30 : 0xff1c1e2c;
    const U dim = liquid ? 0xffe3ebfc : 0xffafb5cd;
    const U muted = liquid ? 0xffd1dbf1 : 0xff9399b3;
    if (liquid) {
        p.rect(.5f, .5f, WIDTH - 1, HEIGHT - 1, 22,
               v.panelTint == 0 ? 0x70101a2d : 0x9b0b1425, 0x99ecf6ff, 1.f);
        p.line(25, 1.2f, WIDTH * .60f, 1.2f, 1.1f, 0x70ffffff);
        p.line(WIDTH * .62f, HEIGHT - 1.3f, WIDTH - 26, HEIGHT - 1.3f, 1.1f, 0x49c4e7ff);
    } else {
        p.rect(0, 0, WIDTH, HEIGHT, 0, 0xff10111b);
    }
    p.logo(20, 14, 33);
    p.txt(L"Lưu Ly", 60, 11, 72, 38, 19, white, 0, true);
    p.txt(L"3.6.4", 129, 15, 39, 33, 10.5f, muted, 0, true);
    p.rect(169, 12, 266, 37, 13, boxBg, 0x25ffffff);
    const wchar_t *pages[] = {L"Nhanh", L"Giao diện", L"Thanh tác vụ"};
    const int left[] = {173, 243, 328, 431};
    const int page = v.quick ? 0 : v.controls ? 2 : 1;
    for (int i = 0; i < 3; ++i) {
        const int w = left[i + 1] - left[i];
        if (page == i)
            p.rect(left[i], 16, w, 29, 10, mix(boxBg, c, .20f), 0x25ffffff);
        p.txt(pages[i], left[i], 16, w, 29, 12.5f, page == i ? c : dim, 1, true);
        reg(PAGE_QUICK + i, left[i], 16, w, 29, 10);
    }
    reg(MINIMIZE, 439, 11, 39, 36, 10);
    p.line(452, 30, 465, 30, 1.35f, dim);
    reg(EXIT_APP, 483, 11, 39, 36, 10);
    p.line(497, 24, 508, 35, 1.4f, dim);
    p.line(508, 24, 497, 35, 1.4f, dim);
    if (liquid) {
        // This window shows what is really underneath, not the sample mountain.
        p.rect(22, 60, 500, 222, 19, 0x0cddf5ff, 0x31ffffff, 1.f);
        const float tagY = v.o.top ? 244.f : 71.f;
        const float tagX = v.o.top == 2 ? 78.f : 36.f;
        p.rect(tagX, tagY, 108, 24, 12, 0x8c0c1628, 0x39ffffff, .7f);
        p.txt(v.panelTint==1 ? L"Kính mờ" : L"Nền trực tiếp", tagX, tagY, 108, 24, 11.5f, white, 1, true);
    } else {
        p.photo(22, 60, 500, 222, 19);
    }
    p.rect(22, 60, 500, 222, 19, 0, 0x35ffffff, 1);
    if (v.o.widget) {
        int y = v.o.top ? 105 : 83;
        p.txt(v.shortDate, 99, y, 346, 20, 11, white, 1, true);
        p.txt(v.hour, 99, y + 13, 346, 62, 52, white, 1, false, true);
        p.rect(224, y + 76, 96, 20, 10, 0x71404a70, 0x65ffffff, 1);
        wchar_t caption[48];
        swprintf(caption, 48, L"Tập trung   %02d:%02d", v.timer.seconds() / 60, v.timer.seconds() % 60);
        p.txt(caption, 222, y + 76, 100, 20, 9, white);
    }
    // Miniature of the selected layout. Actual pins come from Windows.
    if (v.o.top >= 2) {
        float x = v.o.top == 2 ? 32 : 472, y = v.o.align == 1 ? 69 : v.o.align == 2 ? 104 : 86;
        p.rect(x, y, 30, 169, 15, t.glass, 0x65ffffff, .9f);
        p.rect(x + 9, y + 7, 12, 2, 1, 0xaaffffff);
        const U tiles[] = {0xff42b5ff, 0xff9576fa, 0xffffcc49, 0xff3ac49c,
                           0xff6d9df8, 0xfff78f85, 0xffbad7fc};
        for (int i = 0; i < 7; i++) {
            float cy = y + 22 + 21.7f * i;
            p.rect(x + 7.5f, cy - 7, 15, 15, 4, tiles[i]);
            if (!i) {
                p.line(x + 15, cy - 7, x + 15, cy + 8, 1.2f, ink);
                p.line(x + 7.5f, cy + .5f, x + 22.5f, cy + .5f, 1.2f, ink);
            }
        }
    } else {
        int dxDock = v.o.align == 1 ? -40 : v.o.align == 2 ? 40 : 0;
        int dockY = v.o.top ? 69 : 240;

        const U icons[] = {0xff43aaff, 0xffffca48, 0xff27cbbc, 0xff79afff, 0xff8865ed, 0xfffd928a};
        for (int i = 0; i < 3; i++) {
            if ((i == 0 && !v.o.tools[11]) || (i == 2 && !v.o.tools[14] && !v.o.tools[15] && !v.o.tools[16] &&
                                               !v.o.tools[17] && !v.o.tools[32] && !v.o.tools[2]))
                continue;
            float w = i == 1 ? 207 : 86;
            int x = i == 0 ? 77 : (i == 1 ? 169 : 382);
            p.rect(x + dxDock, dockY, w, 30, 15, t.glass, 0x65ffffff, .9f);
        }
        U fg = v.o.theme == 2 ? ink : white;
        if (v.o.tools[11]) {
            p.rect(86 + dxDock, dockY + 12, 6, 6, 3, v.o.theme == 2 ? 0xff9b5296 : c);
            p.txt(L"Xin chào", 95 + dxDock, dockY, 60, 30, 9, fg);
        }
        if (v.o.bounce() && v.o.tools[28])
            reg(MINIATURE, 169 + dxDock, dockY, 207, 30, 15);
        auto magnification = [&](float center) {
            float q = fmaxf(0, 1 - fabsf(v.cursor - center) / 56.f);
            return (v.o.bounce() && v.o.tools[28] ? v.alpha[MINIATURE] : 0) * q * q * (3 - 2 * q) *
                   (v.o.tools[4] ? .56f : .30f);
        };
        int buttons = v.o.tools[1] ? (v.o.tools[8] + v.o.tools[9] + v.o.tools[10] + v.o.tools[40]) : 0;
        float step = 183.f / (4 + buttons + v.o.tools[7]);
        for (int i = 0; i < 6; i++) {
            if (!i && !v.o.tools[7])
                continue;
            float cx = 181.f + dxDock + (i == 0 ? 0 : i - 1 + buttons + v.o.tools[7]) * step;
            float z = magnification(cx);
            float d = (12 + v.o.size * 2.5f) * (1 + z);
            float x = cx + (cx - v.cursor) * .46f * z - d / 2;
            float y = dockY + 15 - d / 2 + (v.o.top ? 1 : -1) * (d - 12 - v.o.size * 2.5f) / 2;
            if (!i) {
                for (int j = 0; j < 4; j++)
                    p.rect(x + (j % 2) * (d + 1) / 2, y + (j / 2) * (d + 1) / 2, (d - 1) / 2, (d - 1) / 2,
                           .5f, icons[i]);
            } else if (i == 1) {
                p.rect(x, y + 1, d * .55f, 5, 1.6f, 0xffffa339);
                p.rect(x, y + 3, d, d - 4, 2.5f, icons[i]);
                p.rect(x + 3, y + d - 4, d - 6, 3, 1, 0xff28abff);
            } else if (i == 2) {
                p.rect(x, y, d, d, 4, 0xff8372f6);
                p.line(x + 3, y + d * .55f, x + d * .42f, y + d * .72f, 1.8f, white);
                p.line(x + d * .42f, y + d * .72f, x + d - 3, y + 4, 1.8f, white);
            } else if (i == 3) {
                p.rect(x, y, d, d, d * .5f, white);
                p.line(x + d / 2, y + 3, x + d / 2, y + d / 2, 1.3f, ink);
                p.line(x + d / 2, y + d / 2, x + d - 3, y + d - 4, 1.3f, ink);
            } else if (i == 4) {
                p.rect(x + 1, y, d - 2, d, 2, 0xff51bdff);
                p.rect(x + 3, y + 3, d - 6, d - 5, 1, white);
                for (int j = 0; j < 3; j++)
                    p.line(x + 4, y + 5 + j * 2, x + d - 4, y + 5 + j * 2, .7f, 0xff5f99ce);
            } else {
                p.rect(x, y, d, d, 3, white);
                p.rect(x, y, d, 4, 1.4f, icons[i]);
                p.rect(x + d * .32f, y + d * .45f, d * .36f, d * .26f, 1, 0xff66759e);
            }
        }
        if (buttons) {
            int n = v.o.tools[7];
            for (int j = 0; j < 4; ++j)
                if (v.o.tools[j == 3 ? 40 : 8 + j]) {
                    float x = 181.f + dxDock + step * (n++) - 6, y = dockY + 9;
                    if (!j) {
                        p.rect(x, y, 9, 9, 4.5, 0, fg, 1.4f);
                        p.line(x + 8, y + 8, x + 12, y + 12, 1.5f, fg);
                    } else if (j == 1) {
                        p.rect(x, y, 10, 9, 2, 0, fg, 1.2f);
                        p.rect(x + 3, y + 4, 10, 9, 2, boxBg, fg, 1.2f);
                    } else if (j == 3) {
                        p.line(x + 6, y, x + 6, y + 8, 1.3f, fg);
                        p.line(x + 2, y + 4, x + 6, y + 8, 1.3f, fg);
                        p.line(x + 6, y + 8, x + 10, y + 4, 1.3f, fg);
                        p.line(x + 1, y + 11, x + 11, y + 11, 1.3f, fg);
                    } else {
                        p.rect(x, y, 12, 12, 3, 0xff62b7ff);
                        p.rect(x + 2, y + 2, 4, 8, 1.5, white);
                    }
                }
        }
        float sx = 389 + dxDock;
        if (v.o.tools[14]) {
            for (int i = 0; i < 3; i++)
                p.rect(sx + i * 4, dockY + 18 - i * 3, 2.5f, 3 + i * 3, 1, fg);
            sx += 15;
        }
        if (v.o.tools[15]) {
            p.rect(sx, dockY + 13, 5, 5, 1, fg);
            p.line(sx + 5, dockY + 11, sx + 5, dockY + 20, 2, fg);
            p.line(sx + 8, dockY + 13, sx + 8, dockY + 18, 1, fg);
            sx += 13;
        }
        if (v.o.tools[16]) {
            p.rect(sx, dockY + 11, 12, 8, 2, 0, fg, 1);
            p.rect(sx + 1.5f, dockY + 12.5f, 7, 5, 1, fg);
        }
        if (v.o.tools[17])
            p.txt(v.hour, 431 + dxDock, dockY + (v.o.tools[32] ? -5 : 0), 34, 30, 9, fg, 1, true);
        if (v.o.tools[32])
            p.txt(v.compact, 429 + dxDock, dockY + (v.o.tools[17] ? 5 : 0), 36, 30, 7, fg, 1);
    }
    if (!v.o.top) {
        p.rect(479, 72, 31, 31, 15, 0x55102140, 0x44ffffff, .7f);
        reg(FULL, 479, 72, 31, 31, 15);
        for (int j = 0; j < 4; j++) {
            int x = 488 + (j % 2) * 13, y = 81 + (j / 2) * 13;
            p.line(x, y, x + (j % 2 ? -4 : 4), y, 1.4f, white);
            p.line(x, y, x, y + (j / 2 ? -4 : 4), 1.4f, white);
        }
    } else {
        p.rect(479, 239, 31, 31, 15, 0x75102140, 0x44ffffff, .7f);
        reg(FULL, 479, 239, 31, 31, 15);
        for (int j = 0; j < 4; j++) {
            int x = 488 + (j % 2) * 13, y = 248 + (j / 2) * 13;
            p.line(x, y, x + (j % 2 ? -4 : 4), y, 1.4f, white);
            p.line(x, y, x, y + (j / 2 ? -4 : 4), 1.4f, white);
        }
    }
    if (v.quick) {
        p.txt(L"Cài đặt nhanh", 24, 290, 160, 33, 15, white, 0, true);
        p.txt(v.mode ? L"Mở Cài đặt dock để chỉnh trực tiếp" : L"Thay đổi được lưu tự động",
              191, 290, 329, 33, 12, dim, 2);
        auto choose = [&](int y, const wchar_t *label, int active, const wchar_t **names, const int *ids, int count) {
            p.rect(22, y, 500, 46, 13, boxBg, 0x19ffffff);
            p.txt(label, 35, y, 125, 46, 13, edit ? white : dim, 0, true);
            p.rect(163, y + 6, 352, 34, 10, liquid ? 0x61101728 : 0xff121420);
            float w = 346.f / count;
            for (int i = 0; i < count; ++i) {
                float x = 166 + w * i;
                if (active == i)
                    p.rect(x, y + 9, w, 28, 8, mix(boxBg, c, .20f), 0x22ffffff);
                p.txt(names[i], x, y + 9, w, 28, 12.5f, active == i ? c : dim, 1, active == i);
                reg(ids[i], x, y + 9, w, 28, 8, edit);
            }
        };
        const wchar_t *hides[] = {L"Tắt", L"Khi bị che", L"Luôn ẩn"};
        const int hideIds[] = {HIDE_NEVER, HIDE_COVERED, HIDE_ALWAYS};
        choose(325, L"Tự ẩn dock", v.o.autohide == 2 ? 1 : v.o.autohide == 1 ? 2 : 0, hides, hideIds, 3);
        const wchar_t *sides[] = {L"Dưới", L"Trên", L"Trái", L"Phải"};
        const int sideIds[] = {BELOW, ABOVE, LEFT_EDGE, RIGHT_EDGE};
        choose(378, L"Vị trí dock", v.o.top, sides, sideIds, 4);

        const wchar_t *anchor[] = {v.o.top >= 2 ? L"Trên" : L"Trái", L"Giữa",
                                   v.o.top >= 2 ? L"Dưới" : L"Phải"};
        const int alignIds[] = {ANCHOR_LEFT, ANCHOR_LEFT+1, ANCHOR_RIGHT};
        choose(431, L"Căn dock", v.o.align == 0 ? 1 : v.o.align == 1 ? 0 : 2, anchor, alignIds, 3);
        for (int j = 0; j < 2; ++j) {
            const int i = quickPrefs[j], x = 22 + j * 254, y = 484;
            const bool on = v.o.tools[i];
            p.rect(x, y, 246, 40, 12, boxBg, 0x19ffffff);
            p.txt(captions[i], x + 13, y, 181, 40, 12.5f, edit ? white : dim, 0);
            p.rect(x + 196, y + 9, 38, 22, 11, on ? (edit ? c : mix(boxBg, c, .52f)) : 0xff41455a);
            p.rect(x + 199 + (on ? 16 : 0), y + 12, 16, 16, 8, on ? ink : white);
            reg(PREF_FIRST + i, x, y, 246, 40, 12, edit);
        }
        p.txt(L"Chọn Thanh tác vụ để chỉnh nút, chuột, touchpad và hiệu ứng.",
              24, 533, 494, 28, 12, muted, 1);
    } else if (!v.controls) {
        p.txt(L"Chủ đề", 24, 293, 180, 33, 15, white, 0, true);
        const wchar_t *desc[] = {L"Nền trong  ·  Khúc xạ ở viền", L"Kính đen  ·  Phản hồi nhanh",
                                 L"Kính sáng  ·  Chậm rãi", L"Nền đặc  ·  Ít hiệu ứng"};
        p.txt(v.mode ? L"Dừng dock để đổi chủ đề" : desc[v.o.theme], 190, 293, 330, 33, 12, dim, 2);
        for (int i = 0; i < 4; i++) {
            int x = 22 + i * 127;
            bool sel = v.o.theme == i;
            p.rect(x, 331, 119, 50, 13, sel ? mix(boxBg, c, .13f) : boxBg, sel ? c : 0x1effffff,
                   sel ? 1.4f : 1);
            p.rect(x + 11, 345, 22, 22, 11, themes[i].accent);
            p.rect(x + 13, 347, 18, 18, 9, themes[i].glass, 0x70ffffff, .75f);
            p.rect(x + 16, 349, 7, 3, 1.5, 0xaaffffff);
            p.txt(themes[i].name, x + 37, 331, 79, 50, i == 0 ? 11.7f : 13.f, sel ? white : dim, 0, sel);
            reg(THEME1 + i, x, 331, 119, 50, 13, edit);
        }
        auto strip = [&](int x, int w, const wchar_t *label, int start, int total, int active,
                         const wchar_t **names) {
            p.txt(label, x + 2, 390, w, 31, 13, dim, 0, true);
            p.rect(x, 424, w, 40, 12, liquid ? 0x77111b30 : 0xff1b1d2b, 0x14ffffff, .9f);
            float bw = float(w - 8) / total;
            for (int i = 0; i < total; i++) {
                float left = x + 4 + bw * i;
                if (active == i)
                    p.rect(left, 428, bw, 32, 9, 0xff34394f, 0x25ffffff, .8f);
                p.txt(names[i], left, 428, bw, 32, 13, active == i ? white : dim, 1, active == i);
                reg(start + i, left, 428, bw, 32, 9, edit);
            }
        };
        const wchar_t *sz[] = {L"Nhỏ", L"Vừa", L"Lớn"};
        wchar_t sizeLabel[64] = L"Kích thước biểu tượng";
        if (v.o.customIconSize)
            swprintf(sizeLabel, 64, L"Kích thước biểu tượng · %d px", v.o.customIconSize);
        strip(22, 245, sizeLabel, SMALL, 3, v.o.customIconSize ? -1 : v.o.size, sz);
        auto toggle = [&](int x, int y, const wchar_t *name, bool on, int id, bool enabled) {
            p.txt(name, x + 3, y, 195, 40, 13.5f, enabled ? white : muted, 0);
            p.rect(x + 202, y + 9, 40, 22, 11, on ? c : 0xff41455a);
            p.rect(x + 205 + (on ? 18 : 0), y + 12, 16, 16, 8, on ? ink : white);
            reg(id, x, y, 245, 40, 10, enabled);
        };
        toggle(277, 424, L"Phóng to khi rê chuột", v.o.bounce(), MAGNIFY, edit && v.o.theme != 3);
        if (v.o.theme == 0 && v.transparency) {
            p.txt(L"Nền cửa sổ Lưu Ly", 25, 474, 240, 36, 13.5f, white, 0, true);
            p.rect(277, 473, 245, 38, 12, boxBg, 0x25ffffff);
            const wchar_t *levels[] = {L"Trong", L"Mờ", L"Đặc"};
            for (int i = 0; i < 3; ++i) {
                float x = 281.f + i * 79.f;
                bool selected = i == v.panelTint;
                if (selected) p.rect(x, 477, 79, 30, 9, c);
                p.txt(levels[i], x, 477, 79, 30, 12.5f, selected ? ink : dim, 1, true);
                reg(PANEL_CLEAR+i, x, 477, 79, 30, 9, !v.busy);
            }
        } else if (v.o.theme == 0) {
            p.txt(L"Windows đang tắt hiệu ứng trong suốt", 24, 472, 298, 36, 12, dim, 0);
            p.rect(329, 473, 193, 36, 10, boxBg, 0x25ffffff);
            p.txt(L"Mở cài đặt màu", 329, 473, 193, 36, 12.5f, c, 1, true);
            reg(OPEN_TRANSPARENCY, 329, 473, 193, 36, 10);
        } else {
            p.txt(L"Chọn Liquid Glass để nhìn xuyên qua cửa sổ và dock.",
                  22, 472, 500, 36, 12, dim, 0);
        }
        toggle(22, 520, L"Đồng hồ trên desktop", v.o.widget, CLOCK, !v.busy);
        p.rect(277, 522, 245, 36, 10, boxBg, 0x20ffffff, 1);
        p.txt(v.wall ? L"Khôi phục hình nền" : L"Đặt hình nền núi tuyết", 277, 522, 245, 36, 13, c, 1, true);
        reg(WALLPAPER, 277, 522, 245, 36, 10, !v.busy);
    } else {
        static const wchar_t *names[] = {L"Nút và nhóm", L"Khay hệ thống", L"Chuột và vuốt", L"Hiệu ứng"};
        p.rect(22, 292, 500, 35, 12, boxBg, 0x14ffffff);
        for (int i = 0; i < 4; i++) {
            int x = 24 + i * 124;
            if (v.section == i)
                p.rect(x, 294, 124, 31, 10, mix(boxBg, c, .19f), 0x1cffffff);
            p.txt(names[i], x, 294, 124, 31, 12.5f, v.section == i ? c : dim, 1, true);
            reg(SECTION_FIRST + i, x, 294, 124, 31, 10);
        }
        for (int j = 0; j < 10; ++j) {
            int i = sections[v.section][j], x = 22 + 254 * (j % 2), y = 334 + 42 * (j / 2);
            bool on = v.o.tools[i];
            p.rect(x, y, 246, 37, 11, boxBg, 0x16ffffff);
            p.txt(captions[i], x + 11, y, 183, 37, 12.5f, edit ? white : dim, 0);
            p.rect(x + 197, y + 8, 38, 21, 10.5f, on ? (edit ? c : mix(boxBg, c, .52f)) : 0xff41455a);
            p.rect(x + 200 + (on ? 17 : 0), y + 11, 15, 15, 7.5f, on ? ink : white);
            reg(PREF_FIRST + i, x, y, 246, 37, 11, edit);
        }

        if (edit) {
            p.txt(L"Đặt lại nhóm", 24, 543, 100, 28, 11.5f, c, 0, true);
            reg(RESET_SECTION, 22, 543, 100, 28, 9);
            const wchar_t *shortTips[] = {L"Tìm kiếm, Tác vụ và Widgets", L"Mũi tên, bàn phím và chuông",
                                          L"Vuốt đổi cửa sổ cùng ứng dụng", L"Tắt riêng từng hiệu ứng"};
            if (v.section == 0 || v.section == 2) {
                int idx = v.section == 0 ? 40 : 41;
                p.rect(140, 543, 171, 28, 10, boxBg, 0x16ffffff);
                p.txt(captions[idx], 151, 543, 115, 28, 12, white, 0);
                p.rect(267, 548, 33, 18, 9, v.o.tools[idx] ? c : 0xff41455a);
                p.rect(270 + (v.o.tools[idx] ? 15 : 0), 551, 12, 12, 6, v.o.tools[idx] ? ink : white);
                reg(PREF_FIRST + idx, 140, 543, 171, 28, 9);
            } else
                p.txt(shortTips[v.section], 121, 543, 217, 28, 11, dim, 1);
        } else {
            p.txt(L"Mở Cài đặt dock bên dưới để chỉnh trực tiếp.", 24, 543, 313, 28, 11.5f, dim, 0);
        }
        p.txt(L"Cài đặt thanh Windows", 335, 543, 185, 28, 12, c, 2, true);
        reg(OPEN_WINDOWS, 335, 543, 185, 28, 9);
    }
    p.line(23, 574, 521, 574, 1, 0x1bffffff);
    p.rect(25, 591, 7, 7, 3.5f, v.mode ? 0xff77dbb2 : c);
    p.rect(310, 581, 116, 28, 10, v.updateReady ? c : mix(boxBg,c,.14f), 0x3fffffff, 1);
    p.txt(v.updateButton, 311, 581, 114, 28, 12, v.updateReady ? ink : c, 1, true);
    reg(UPDATE_APP, 310, 581, 116, 28, 10, !v.busy && !v.updating);
    reg(QUIT_ALL, 430, 580, 92, 30, 10, !v.busy);
    p.txt(L"Thoát hẳn", 430, 580, 92, 30, 12.5f, v.hot == QUIT_ALL ? white : dim, 1, true);
    p.txt(v.status ? v.status
                   : v.updateStatus ? v.updateStatus
                   : (v.mode == 1   ? L"Đang chạy thử. Nhấn × để chạy nền."
                      : v.mode == 2 ? L"Dock đang bật. Nhấn × để chạy nền."
                                    : L"Chạy thử giữ thanh tác vụ Windows."),
          40, 578, 264, 32, 12.f, dim, 0);
    auto button = [&](int id, int x, const wchar_t *name, bool main) {
        p.rect(x, 614, 245, 43, 12, main ? c : 0xff262a3c, main ? 0 : 0x23ffffff, 1);
        p.txt(name, x, 614, 245, 43, 14, main ? ink : white, 1, true);
        reg(id, x, 614, 245, 43, 12, !v.busy);
    };
    if (v.mode) {
        button(STOP_DOCK, 22, L"Dừng dock", false);
        button(SETTINGS, 277, L"Cài đặt dock", true);
    } else {
        button(TRY_DOCK, 22, L"Chạy thử", false);
        button(APPLY_DOCK, 277, L"Áp dụng dock", true);
    }
}
template <class Painter> void clockView(Painter &p, View &v, bool hover) {
    U accent = themes[v.o.theme].accent;
    p.txt(v.date, 0, 8, WWIDGET, 31, 15, 0x36030b26, 1, true);
    p.txt(v.date, 0, 7, WWIDGET, 31, 15, white, 1, true);
    p.txt(v.hour, 2, 20, WWIDGET, 151, 129, 0x32121c38, 1, false, true);
    p.txt(v.hour, 0, 17, WWIDGET, 151, 129, 0xfffafaff, 1, false, true);
    int sec = v.timer.seconds();
    p.rect(114, 173, 214, 42, 21, hover ? 0xca162241 : 0x9b111d3c, 0x61ffffff, 1);
    if (v.timer.end) {
        p.rect(137, 188, 3, 12, 1, accent);
        p.rect(143, 188, 3, 12, 1, accent);
    } else {
        for (int i = 0; i < 10; i++)
            p.line(137 + i, 188 + i * .6f, 137 + i, 200 - i * .6f, 1.4f, accent);
    }
    wchar_t buf[32];
    swprintf(buf, 32, L"%02d:%02d", sec / 60, sec % 60);
    p.txt(sec ? (v.timer.end ? L"Tạm dừng" : L"Tập trung") : L"Xong rồi", 151, 173, 86, 42, 14, white, 1,
          true);
    p.line(245, 187, 245, 201, 1, 0x77ffffff);
    p.txt(buf, 247, 173, 69, 42, 15, white, 1, true);
}
