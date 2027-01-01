#pragma once
#include <stdint.h>
#include <stdio.h>
#include <wchar.h>
struct Preset {
    const wchar_t *name;
    unsigned accent, glass;
    const char *hex, *theme, *material, *tone, *curve, *speed;
};
static const Preset themes[] = {
    {L"Liquid Glass", 0xffb2cbff, 0x4c243256, "#B2CBFF", "dark", "live", "0.55", "springy", "normal"},
    {L"Hắc ngọc", 0xff8de6d3, 0xdb030509, "#8DE6D3", "dark", "live", "0.85", "springy", "snappy"},
    {L"Sương mai", 0xfff8c6dd, 0xadeaeaff, "#95568A", "light", "live", "0.57", "springy", "relaxed"},
    {L"Tĩnh lặng", 0xffcfbaff, 0xff212338, "#CFBAFF", "dark", "solid", "0.95", "calm", "snappy"}};
static const int sizes[] = {23, 29, 32};
static const int lengths[] = {15, 25, 50};
static const wchar_t *days[] = {L"Chủ nhật", L"Thứ Hai", L"Thứ Ba", L"Thứ Tư",
                                L"Thứ Năm",  L"Thứ Sáu", L"Thứ Bảy"};
static const wchar_t *dates[] = {L"CHỦ NHẬT", L"THỨ HAI", L"THỨ BA", L"THỨ TƯ",
                                 L"THỨ NĂM",  L"THỨ SÁU", L"THỨ BẢY"};
static constexpr int FULLSCREEN_HIDE = 42, MOVE_DOCK = 43, PREF_COUNT = 44;
static constexpr int quickPrefs[] = {FULLSCREEN_HIDE, MOVE_DOCK};
struct Options {
    int align = 0, theme = 0, size = 1, top = 0, widget = 0, zoom = 1, autohide = 0, minutes = 1;
    int customIconSize = 0;
    int tools[PREF_COUNT] = {0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
                             0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1};
    bool bounce() const {
        return zoom && theme != 3;
    }
};
struct Focus {
    uint64_t end = 0, left = 1500000;
    void reset(int i) {
        end = 0;
        left = lengths[i] * 60000u;
    }
    bool step(uint64_t now) {
        if (!end)
            return false;
        if (now < end) {
            left = end - now;
            return false;
        }
        end = 0;
        left = 0;
        return true;
    }
    void toggle(uint64_t now, int i) {
        if (end) {
            step(now);
            end = 0;
        } else {
            if (!left)
                reset(i);
            end = now + left;
        }
    }
    int seconds() const {
        return (int)((left + 999) / 1000);
    }
};
static const char *fields[PREF_COUNT] = {"native_start",
                                         "windows_buttons",
                                         "windows_status",
                                         "group_picker",
                                         "large_lens",
                                         "all_screens",
                                         "labels",
                                         "show_start",
                                         "show_search",
                                         "show_tasks",
                                         "show_widgets",
                                         "show_home",
                                         "show_tray",
                                         "show_language",
                                         "show_network",
                                         "show_sound",
                                         "show_battery",
                                         "show_time",
                                         "show_bell",
                                         "show_desktop",
                                         "wheel_volume",
                                         "wheel_guard",
                                         "scroll_apps",
                                         "horizontal_apps",
                                         "touchpad",
                                         "reorder",
                                         "file_hover",
                                         "middle_enabled",
                                         "animations",
                                         "bounce_icons",
                                         "window_hover",
                                         "window_count",
                                         "show_date",
                                         "show_pins",
                                         "slow_hover",
                                         "hover_lift",
                                         "middle_click_closes",
                                         "press_effect",
                                         "entry_wave",
                                         "light_effect",
                                         "show_downloads",
                                         "navigate", "fullscreen_hide", "move_dock"};
static const wchar_t *keys[PREF_COUNT] = {L"windowsStartV3",
                                          L"buttons",
                                          L"status",
                                          L"groupPicker",
                                          L"largeLens",
                                          L"monitors",
                                          L"labels",
                                          L"show_start",
                                          L"show_search",
                                          L"show_tasks",
                                          L"show_widgets",
                                          L"show_home",
                                          L"show_tray",
                                          L"show_language",
                                          L"show_network",
                                          L"show_sound",
                                          L"show_battery",
                                          L"show_time",
                                          L"show_bell",
                                          L"show_desktop",
                                          L"wheel_volume",
                                          L"wheel_guard",
                                          L"scroll_apps",
                                          L"horizontal_apps",
                                          L"touchpad",
                                          L"reorder",
                                          L"file_hover",
                                          L"middle_enabled",
                                          L"animations",
                                          L"bounce_icons",
                                          L"window_hover",
                                          L"window_count",
                                          L"show_date",
                                          L"show_pins",
                                          L"slow_hover",
                                          L"hover_lift",
                                          L"middle_click_closes",
                                          L"press_effect",
                                          L"entry_wave",
                                          L"light_effect",
                                          L"downloads",
                                          L"navigate", L"fullscreenHide", L"moveDock"};
static const wchar_t *captions[PREF_COUNT] = {L"Start của Windows",
                                              L"Nhóm phím tắt",
                                              L"Phím tắt khay",
                                              L"Chọn nhóm cửa sổ",
                                              L"Phóng lớn kiểu Dock",
                                              L"Trên mọi màn hình",
                                              L"Nhãn khi rê chuột",
                                              L"Nút Start",
                                              L"Tìm kiếm",
                                              L"Xem tác vụ",
                                              L"Widgets",
                                              L"Lời chào và tiện ích",
                                              L"Mũi tên khay",
                                              L"Bàn phím",
                                              L"Mạng",
                                              L"Âm lượng",
                                              L"Pin",
                                              L"Giờ",
                                              L"Thông báo",
                                              L"Hiện màn hình nền",
                                              L"Cuộn trên loa",
                                              L"Cần Ctrl để chỉnh âm",
                                              L"Cuộn dọc đổi cửa sổ",
                                              L"Vuốt ngang đổi cửa sổ",
                                              L"Chế độ touchpad",
                                              L"Kéo để sắp xếp",
                                              L"Giữ tệp để mở cửa sổ",
                                              L"Dùng chuột giữa",
                                              L"Bật hiệu ứng",
                                              L"Biểu tượng nảy",
                                              L"Xem trước cửa sổ",
                                              L"Đếm cửa sổ",
                                              L"Ngày",
                                              L"Biểu tượng khay ghim",
                                              L"Chờ lâu hơn khi rê",
                                              L"Nâng khi rê",
                                              L"Chuột giữa đóng nhóm",
                                              L"Nhún khi nhấn",
                                              L"Sóng khi hiện dock",
                                              L"Ánh sáng khi nhấn",
                                              L"Tải xuống",
                                              L"Vuốt và Back", L"Ẩn khi toàn màn hình", L"Kéo dock sang cạnh khác"};
static constexpr int sections[4][10] = {{7, 0, 1, 8, 9, 10, 11, 19, 5, 3},
                                        {2, 12, 13, 18, 14, 15, 16, 33, 32, 17},
                                        {24, 25, 20, 21, 22, 23, 26, 34, 27, 36},
                                        {28, 4, 29, 35, 37, 39, 38, 30, 6, 31}};
static const char *yes(bool value) {
    return value ? "true" : "false";
}
static int profile(char *buf, size_t cap, const Options &o) {
    const Preset &t = themes[o.theme];
    char options[2048] = {};
    size_t used = 0;
    for (int i = 0; i < PREF_COUNT; ++i) {
        int n = snprintf(options + used, sizeof(options) - used, "%s = %s\n", fields[i], yes(o.tools[i]));
        if (n < 0 || size_t(n) >= sizeof(options) - used)
            return -1;
        used += size_t(n);
    }
    return snprintf(
        buf, cap,
        "# Luu Ly Desktop 3.6.4 | modified Smooth 0.6.0\n"
        "[general]\nlanguage = \"vi\"\nname = \"\"\nsize = \"normal\"\n"
        "replace_taskbar = true\nwin_key = true\nalt_tab = false\nmedia_keys = false\nclips_key = false\n"
        "clock = \"h24\"\nweek_starts_monday = true\nwelcomed = true\nupdates = false\n\n"
        "[look]\ntheme = \"%s\"\nglass = \"%s\"\ntint = %s\naccent = \"%s\"\nliquid = %s\nrefraction = \"soft\"\n"
        "style = \"%s\"\nspeed = \"%s\"\nmarquee = %s\nalbum_colour = true\n\n"
        "[bar]\ndock_align = %d\nrail = %d\nedge = \"%s\"\norder = [\"pill\", \"apps\", \"tray\", "
        "\"status\", "
        "\"show-desktop\"]\n"
        "%sfloating_panels = true\nhide = \"%s\"\nreserve_space = true\nicon_size = %d.0\nmagnify = %s\n\n"
        "[home]\nmedia = true\ntimer = true\nstash = false\ntodo = true\nnotifications = false\ncalendar = "
        "true\nfocus_minutes = %d\n\n"
        "[alerts]\nin_pill = false\ncodes = false\nshots = false\nagents = \"off\"\n\n"
        "[feeds]\nclipboard = false\n\n[ai]\nt3 = false\nclaude = false\ncodex = false\nwarn = false\n\n"
        "[games]\nstep_aside = true\n",
        t.theme, t.material, t.tone, t.hex, yes(o.theme == 0), t.curve, t.speed, o.theme == 3 || !o.tools[28] ? "false" : "true",
        o.align, o.top >= 2 ? o.top : 0, o.top == 1 ? "top" : "bottom", options,
        o.autohide == 2 ? "covered"
        : o.autohide    ? "always"
                        : "never",
        sizes[o.size], yes(o.bounce()), lengths[o.minutes]);
}
