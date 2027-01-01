#include "layout.h"
#include "profile.h"
#include <cassert>
#include <initializer_list>
#include <clocale>
#include <cstdlib>
#include <cstring>
// A second painter for reviewing the same drawing commands and control geometry on any OS.
struct Check {
    bool draw = false;
    void begin() {
        draw = true;
        puts("<svg xmlns='http://www.w3.org/2000/svg' width='544' height='674'>");
    }
    void end() {
        draw = false;
        puts("</svg>");
    }
    void rect(float x, float y, float w, float h, float r, U c, U b = 0, float s = 1) {
        if (draw)
            printf("<rect x='%g' y='%g' width='%g' height='%g' rx='%g' fill='#%06x' fill-opacity='%.3f' "
                   "stroke='#%06x' stroke-opacity='%.3f' stroke-width='%g'/>\n",
                   x, y, w, h, r, c & 0xffffff, (c >> 24) / 255., b & 0xffffff, (b >> 24) / 255., s);
    }
    void txt(const wchar_t *t, float x, float y, float w, float h, float z, U c, int align = 1,
             bool bold = false, bool light = false) {
        if (draw)
            printf("<text fill='#%06x' text-anchor='%s' x='%g' y='%g' font-size='%g' font-family='Segoe UI, "
                   "Arial' font-weight='%d'>%ls</text>\n",
                   c & 0xffffff,
                   align == 0   ? "start"
                   : align == 1 ? "middle"
                                : "end",
                   x + align * w / 2, y + h / 2 + z * .34, z,
                   bold    ? 600
                   : light ? 300
                           : 400,
                   t);
    }
    void line(float x, float y, float a, float b, float s, U c) {
        if (draw)
            printf("<path stroke='#%06x' stroke-width='%g' d='M%g %g L%g %g'/>\n", c & 0xffffff, s, x, y, a,
                   b);
    }
    void logo(float x, float y, float w) {
        if (draw)
            printf("<image x='%g' y='%g' width='%g' height='%g' href='Crystal.svg'/>", x, y, w, w);
    }
    void photo(float x, float y, float w, float h, float r) {
        if (draw)
            printf("<clipPath id='a'><rect x='%g' y='%g' width='%g' height='%g' rx='%g'/></clipPath><image "
                   "x='%g' y='%g' width='%g' height='%g' preserveAspectRatio='xMidYMid slice' "
                   "clip-path='url(#a)' href='../Art/Alpenglow.png'/>",
                   x, y, w, h, r, x, y, w, h);
    }
};
int main() {
    setlocale(LC_ALL, "");
    View v;
    v.o.widget = 1;
    if (getenv("LL_SECTION"))
        v.section = atoi(getenv("LL_SECTION")) % 4;
    v.controls = getenv("LL_CONTROLS") != nullptr;
    v.quick = getenv("LL_QUICK") != nullptr;
    Check p;
    p.begin();
    panel(p, v);
    p.end();
    for (int m = 0; m < 3; m++)
        for (int i = 0; i < 4; i++)
            for (int k = 0; k < 3; k++)
                for (int top = 0; top < 4; top++)
                    for (int hide = 0; hide < 3; hide++)
                        for (int anchor = 0; anchor < 3; anchor++)
                            for (int zoom = 0; zoom < 2; zoom++) {
                                v.o.minutes = m;
                                v.o.theme = i;
                                v.o.size = k;
                                v.o.top = top;
                                v.o.autohide = hide;
                                v.o.align = anchor;
                                v.o.zoom = zoom;
                                char a[4096];
                                int l = profile(a, sizeof(a), v.o);
                                assert(l > 0 && l < 4096);
                                FILE *f = tmpfile(), *to = tmpfile();
                                assert(f && to);
                                fprintf(f, "%s\n[bar.icons]\ncustom = \"pin\"\n", a);
                                rewind(f);
                                assert(patchProfile(f, to, v.o));
                                rewind(to);
                                char raw[8192] = {};
                                size_t n = fread(raw, 1, 8191, to);
                                assert(n > 0 && strstr(raw, "native_start = false") &&
                                       strstr(raw, "win_key = true") && strstr(raw, "dock_align = ") &&
                                       strstr(raw, "show_downloads = true") &&
                                       strstr(raw, "custom = \"pin\""));
                                for (const char *key : fields) {
                                    char field[64];
                                    snprintf(field, sizeof(field), "\n%s = ", key);
                                    char *found = strstr(raw, field);
                                    assert(found && !strstr(found + 1, field));
                                }
                                fclose(f);
                                fclose(to);
                                if (!anchor && getenv("LL_PROFILE_TEST")) {
                                    char name[120];
                                    snprintf(name, 120, "build/toml/p%d%d%d%d%d%d.toml", m, i, k, top, hide,
                                             zoom);
                                    FILE *test = fopen(name, "wb");
                                    assert(test);
                                    fwrite(a, 1, l, test);
                                    fclose(test);
                                }
                                for (int page = 0; page < 6; page++)
                                    for (int mode = 0; mode <= 2; mode++) {
                                        v.quick = page == 5;
                                        v.controls = !v.quick && page != 0;
                                        v.section = v.controls ? page - 1 : 0;
                                        v.mode = mode;
                                        panel(p, v);
                                        assert(v.n < CMD_MAX);
                                        assert(v.at(205, 29) == PAGE_QUICK && v.at(285, 29) == PAGE_STYLE &&
                                               v.at(380, 29) == PAGE_DOCK);
                                        if (v.quick) {
                                            for (int j = 0; j < 3; j++)
                                                assert(v.at(223 + j * 115, 348) == (mode ? NONE : HIDE_NEVER + j));
                                            for (int j = 0; j < 2; j++)
                                                assert(v.at(60 + 254 * j, 504) ==
                                                       (mode ? NONE : PREF_FIRST + quickPrefs[j]));
                                        }
                                        assert(v.at(500, 29) == EXIT_APP);
                                        assert(v.at(364, 594) == (v.busy ? NONE : UPDATE_APP));
                                        assert(v.at(477, 594) == (v.busy ? NONE : QUIT_ALL));
                                        for (int j = 0; j < v.n; j++) {
                                            auto r = v.hit[j];
                                            assert(r.x >= 0 && r.y >= 0 && r.x + r.w <= WIDTH &&
                                                   r.y + r.h <= HEIGHT);
                                            assert(v.at(r.x + r.w / 2, r.y + r.h / 2) == r.id);
                                        }
                                        assert(v.at(100, 630) == (mode ? STOP_DOCK : TRY_DOCK));
                                        assert(v.at(360, 630) == (mode ? SETTINGS : APPLY_DOCK));
                                    }
                            }
    for (int i = 0; i < 4; i++) {
        Options o;
        o.tools[1] = 0;
        char config[4096] = {}, patched[8192] = {};
        profile(config, sizeof(config), o);
        char *ord = strstr(config, "order = "), *last = strstr(config, "all_screens = ");
        assert(ord && last && last > ord);
        FILE *f = tmpfile(), *out = tmpfile();
        assert(f && out);
        fwrite(config, 1, ord - config, f);
        if (i == 3)
            fputs("native_start = false\n", f);
        const char *order = i == 1   ? "[\n    \"pill\",\n    \"apps\",\n    \"status\",\n]"
                            : i == 2 ? "[\n\"apps\", \"cpu\", \"status\", \"pill\",\n]"
                                     : "[\"pill\", \"apps\", \"status\"]";
        fprintf(f, "order = %s\npins = [\"demo\"]\n%s", order, last);
        rewind(f);
        assert(patchProfile(f, out, o));
        rewind(out);
        assert(fread(patched, 1, sizeof(patched) - 1, out));
        assert(strstr(patched, "pins = [\"demo\"]") && strstr(patched, "windows_buttons = false"));
        assert((strstr(patched, "show-desktop") != nullptr) == (i < 2));
        if (i >= 2)
            assert(strstr(patched, order));
        fclose(f);
        fclose(out);
    }
    for (int mask = 0; mask < 16; mask++) {
        for (int keep = 0; keep < 2; keep++) {
            Options calm, base;
            calm.theme = 3;
            char config[4096] = {}, raw[8192] = {};
            assert(profile(config, sizeof(config), calm) > 0);
            char *bar = strstr(config, "[bar]\n");
            assert(bar);
            bar += 6;
            FILE *old = tmpfile(), *out = tmpfile();
            assert(old && out);
            fwrite(config, 1, bar - config - 6, old);
            fputs("glass_blur = 71\nlens_strength = 17\n[bar]\n", old);
            const char *opts[] = {"external_open", "external_close", "external_minimize", "external_live"};
            char expected[4][72] = {};
            for (int i = 0; i < 4; i++) {
                snprintf(expected[i], sizeof(expected[i]), "%s = %s\n", opts[i],
                         (mask & (1 << i)) ? "true" : "false");
                fputs(expected[i], old);
            }
            fputs(bar, old);
            rewind(old);
            assert(patchProfile(old, out, base, keep != 0));
            rewind(out);
            assert(fread(raw, 1, sizeof(raw) - 1, out) > 0);
            for (auto &item : expected)
                assert(strstr(raw, item));
            assert(strstr(raw, keep ? "liquid = false" : "liquid = true"));
            assert(strstr(raw, keep ? "glass = \"solid\"" : "glass = \"live\""));
            assert(strstr(raw, "refraction = "));
            assert((strstr(raw, "glass_blur = 71") != nullptr) == (keep != 0));
            assert((strstr(raw, "lens_strength = 17") != nullptr) == (keep != 0));
            assert(!strstr(strstr(raw,"liquid = ")+1, "liquid = "));
            assert(!strstr(strstr(raw,"refraction = ")+1, "refraction = "));
            assert(strstr(raw, keep ? "style = \"calm\"" : "style = \"springy\""));
            assert(strstr(raw, keep ? "speed = \"snappy\"" : "speed = \"normal\""));
            fclose(old);
            fclose(out);
        }
    }
    fprintf(stderr, "PASS motion preferences: 16 toggle combinations with and without changing preset.\n");
    for (int px = 16; px <= 32; ++px) {
        for (int focus : {15, 25, 45, 50, 60, 90}) {
            for (bool overrideSize : {false, true}) {
                Options o;
                char config[4096] = {}, patched[8192] = {}, expected[48];
                assert(profile(config, sizeof(config), o)>0);
                char *size = strstr(config, "icon_size = "), *duration = strstr(config, "focus_minutes = ");
                char *marquee = strstr(config, "marquee = ");
                assert(size && duration && marquee && marquee < size && size < duration);
                FILE *in = tmpfile(), *out = tmpfile();
                assert(in && out);
                fwrite(config, 1, marquee - config, in);
                fputs("marquee = false", in);
                char *next = strchr(marquee, '\n');
                fwrite(next, 1, size - next, in);
                fprintf(in, "icon_size = %d.0", px);
                next = strchr(size, '\n');
                fwrite(next, 1, duration - next, in);
                fprintf(in, "focus_minutes = %d%s", focus, strchr(duration, '\n'));
                rewind(in);
                readIconSize(in, o);
                assert((o.customIconSize ? o.customIconSize : sizes[o.size]) == px);
                rewind(in);
                if (overrideSize) { o.size=2; o.customIconSize=0; }
                assert(patchProfile(in, out, o, true, overrideSize));
                rewind(out);
                assert(fread(patched,1,sizeof(patched)-1,out)>0);
                snprintf(expected,sizeof(expected),"icon_size = %d.0\n",overrideSize ? 32 : px);
                assert(strstr(patched,expected));
                snprintf(expected,sizeof(expected),"focus_minutes = %d\n",focus);
                assert(strstr(patched,expected));
                assert(strstr(patched,"marquee = false"));
                fclose(in);
                fclose(out);
            }
        }
    }
    fprintf(stderr, "PASS 204 dock size, focus, title scrolling and explicit override cases.\n");
    if (getenv("LL_MIGRATE_FROM") && getenv("LL_MIGRATE_TO")) {
        FILE *f = fopen(getenv("LL_MIGRATE_FROM"), "rb"), *out = fopen(getenv("LL_MIGRATE_TO"), "wb");
        assert(f && out);
        if (f && out) {
            Options t;
            t.align = 2;
            t.autohide = 1;
            assert(patchProfile(f, out, t));
        }
        if (f)
            fclose(f);
        if (out)
            fclose(out);
    }
    bool seen[PREF_COUNT] = {};
    v.mode = 0;
    v.quick = true;
    v.controls = false;
    v.o = Options{};
    assert(v.o.tools[MOVE_DOCK] == 1 && v.o.tools[FULLSCREEN_HIDE] == 1);
    panel(p, v);
    assert(v.at(200, 402) == BELOW && v.at(295, 402) == ABOVE);
    assert(v.at(375, 402) == LEFT_EDGE && v.at(485, 402) == RIGHT_EDGE);
    assert(v.at(225, 454) == ANCHOR_LEFT && v.at(465,454) == ANCHOR_RIGHT);
    for (int j = 0; j < 2; ++j) {
        int idx = quickPrefs[j];
        assert(v.at(64 + 254 * j, 504) == PREF_FIRST + idx);
        assert(!seen[idx]);
        seen[idx] = true;
    }
    v.cyclePage(true);
    assert(v.controls && !v.quick);
    v.cyclePage(false);
    assert(v.quick && !v.controls);
    v.cyclePage(false);
    assert(!v.quick && !v.controls);
    for (int i = 0; i < 4; i++) {
        FILE *file = tmpfile();
        assert(file);
        fputs("[bar]\nfullscreen_hide = false\nmove_dock = false\n[bar.icons]\nmove_dock = true\n",file);
        rewind(file);
        Options opts;
        importQuickChoices(file,opts,i & 1,i & 2);
        assert(opts.tools[FULLSCREEN_HIDE] == !(i & 1) && opts.tools[MOVE_DOCK] == !(i & 2));
        fclose(file);
    }
    for (int a = 0; a < 4; a++) {
        v.controls = true;
        v.mode = 0;
        v.section = a;
        v.o = Options{};
        panel(p, v);
        assert(v.at(65, 555) == RESET_SECTION);
        if (a == 0 || a == 2) {
            int idx = a == 0 ? 40 : 41;
            assert(v.at(230, 555) == PREF_FIRST + idx);
            assert(!seen[idx]);
            seen[idx] = true;
        }
        for (int j = 0; j < 10; j++) {
            int i = sections[a][j];
            assert(i >= 0 && i < PREF_COUNT && !seen[i]);
            seen[i] = true;
            assert(v.at(60 + 254 * (j % 2), 352 + 42 * (j / 2)) == PREF_FIRST + i);
            Options t;
            t.tools[i] ^= 1;
            char raw[4096] = {};
            assert(profile(raw, sizeof(raw), t) > 0);
            for (int k = 0; k < PREF_COUNT; k++) {
                char test[100];
                snprintf(test, sizeof(test), "\n%s = %s\n", fields[k], yes(t.tools[k]));
                assert(strstr(raw, test));
            }
        }
    }
    for (bool on : seen)
        assert(on);
    for (int rate : {60, 90, 120, 144, 165, 240}) {
        View m{};
        m.hot = MINIATURE;
        m.cursor = 50;
        m.target = 350;
        const double dt = 1000.0 / rate;
        for (int j = 0; j < rate; ++j) {
            const float last = m.cursor;
            const bool more = advanceHover(m, dt, true);
            assert(m.cursor >= last && m.cursor <= 350.f);
            if (j == rate - 1)
                assert(!more && m.cursor == 350.f && m.alpha[MINIATURE] == 1.f);
        }
        m.target = 75;
        for (int j = 0; j < rate; ++j)
            advanceHover(m, dt, true);
        assert(m.cursor == 75.f && !advanceHover(m, dt, true));
        assert(!advanceHover(m, 0, false) && m.alpha[MINIATURE] == 0.f);
        m.hot = PAGE_DOCK;
        assert(!advanceHover(m, 0, false) && m.alpha[PAGE_DOCK] == 1.f);
    }
    Focus f;
    f.reset(1);
    f.toggle(100, 1);
    assert(f.seconds() == 1500);
    f.toggle(15100, 1);
    assert(!f.end && f.seconds() == 1485);
    f.toggle(50100, 1);
    assert(!f.step(50100 + 1484999));
    assert(f.step(50100 + 1485000) && !f.seconds());
    assert(!f.step(2000000));
    f.toggle(2000100, 2);
    assert(f.seconds() == 3000);
    f.reset(0);
    assert(!f.end && f.seconds() == 900);
    fprintf(stderr, "PASS: 864 profiles, 46656 layouts, 44 controls, timer and custom settings.\n");
}
