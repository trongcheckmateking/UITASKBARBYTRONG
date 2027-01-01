#pragma once
#include "model.h"
#include <string.h>
// Import only values that were not already saved in the controller.
static void importQuickChoices(FILE *file, Options &o, bool fullscreen, bool drag) {
    bool bar = false;
    char line[8192];
    while (fgets(line, sizeof(line), file)) {
        if (line[0] == '[')
            bar = !strncmp(line, "[bar]", 5);
        char key[64] = {}, value[16] = {};
        if (!bar || sscanf(line, "%63s = %15s", key, value) != 2 ||
            (strcmp(value, "true") && strcmp(value, "false")))
            continue;
        if (fullscreen && !strcmp(key, fields[FULLSCREEN_HIDE]))
            o.tools[FULLSCREEN_HIDE] = !strcmp(value, "true");
        if (drag && !strcmp(key, fields[MOVE_DOCK]))
            o.tools[MOVE_DOCK] = !strcmp(value, "true");
    }
}
// A non-preset size belongs to the dock. Reflect the exact choice in the
// controller without projecting it onto one of the three preset values.
static void readIconSize(FILE *file, Options &o) {
    char line[8192];
    bool bar = false;
    while (fgets(line, sizeof(line), file)) {
        if (line[0] == '[') bar = !strncmp(line, "[bar]", 5);
        if (!bar) continue;
        char key[64] = {}, value[16] = {};
        if (sscanf(line, "%63s = %15s", key, value) != 2 || strcmp(key, "icon_size")) continue;
        for (int px = 16; px <= 32; ++px) {
            char raw[16];
            snprintf(raw, sizeof(raw), "%d.0", px);
            if (strcmp(value, raw)) {
                raw[2] = 0;
                if (strcmp(value, raw)) continue;
            }
            o.customIconSize = px;
            for (int i = 0; i < 3; ++i) if (sizes[i] == px) {
                o.customIconSize = 0;
                o.size = i;
            }
            return;
        }
    }
}
// Preserve Smooth's own settings, pin lists, sub-tables and the current session's data.
// Update only scalar appearance fields written by Smooth's TOML serializer.
static bool patchProfile(FILE *old, FILE *out, const Options &o, bool preserveMotion = true,
                         bool sizeChosen = false) {
    char generated[4096] = {};
    int l = profile(generated, sizeof(generated), o);
    if (l <= 0 || l >= (int)sizeof(generated))
        return false;
    if (!old)
        return fwrite(generated, 1, l, out) == (unsigned)l;
    struct Change {
        const char *section;
        const char *key;
        bool done;
    };
    Change scalars[] = {
        {"[general]", "win_key", false},   {"[look]", "theme", false},    {"[look]", "glass", false},
        {"[look]", "tint", false},         {"[look]", "accent", false},   {"[look]", "style", false},
        {"[look]", "speed", false},        {"[look]", "marquee", false},  {"[bar]", "edge", false},
        {"[bar]", "hide", false},          {"[bar]", "icon_size", false}, {"[bar]", "magnify", false},
        {"[home]", "focus_minutes", false}};
    char line[8192], section[128] = "";
    bool legacy = true, upgraded = false;
    while (fgets(line, sizeof(line), old)) {
        if (strstr(line, "native_start = "))
            legacy = false;
        if (!strncmp(line, "dock_align = ", 13))
            upgraded = true;
    }
    if (ferror(old) || fseek(old, 0, SEEK_SET))
        return false;
    while (fgets(line, sizeof(line), old)) {
        if (!strchr(line, '\n') && !feof(old))
            return false;
        char *s = line + strspn(line, " \t");
        if (*s == '[') {
            size_t n = strcspn(s, "\r\n");
            if (n >= sizeof(section))
                return false;
            memcpy(section, s, n);
            section[n] = 0;
            if (!strcmp(section, "[look]") && !preserveMotion) {
                if (fputs(line, out) < 0 ||
                    fprintf(out, "liquid = %s\nrefraction = \"soft\"\n", yes(o.theme == 0)) < 0)
                    return false;
                continue;
            }
        }
        if (!preserveMotion && !strcmp(section, "[look]") &&
            ((!strncmp(s, "liquid", 6) && s[6 + strspn(s+6, " \t")] == '=') ||
             (!strncmp(s, "glass_blur", 10) && s[10 + strspn(s+10, " \t")] == '=') ||
             (!strncmp(s, "lens_strength", 13) && s[13 + strspn(s+13, " \t")] == '=') ||
             (!strncmp(s, "refraction", 10) && s[10 + strspn(s+10, " \t")] == '=')))
            continue;
        if (!strcmp(section, "[bar]")) {
            // Migrate exactly the old default. The user's own layout takes priority.
            if (legacy && !strncmp(s, "order = ", 8)) {
                long pos = ftell(old);
                if (pos < 0)
                    return false;
                char compact[256] = {}, continuation[512];
                size_t i = 0;
                const char *row = s;
                do {
                    for (const char *p = row; *p && i < 255; p++)
                        if (!strchr(" \r\n\t", *p))
                            compact[i++] = (*p == '\'' ? '"' : *p);
                    if (strchr(compact, ']') || i == 255 || !fgets(continuation, sizeof(continuation), old))
                        break;
                    row = continuation;
                } while (true);
                if (ferror(old))
                    return false;
                if (!strcmp(compact, "order=[\"pill\",\"apps\",\"status\"]") ||
                    !strcmp(compact, "order=[\"pill\",\"apps\",\"status\",]")) {
                    if (fputs("order = [\"pill\", \"apps\", \"tray\", \"status\", \"show-desktop\"]\n", out) <
                        0)
                        return false;
                    continue;
                }
                if (fseek(old, pos, SEEK_SET))
                    return false;
            }
            if (!strncmp(s, "rail", 4) && s[4 + strspn(s + 4, " \t")] == '=')
                continue;
            bool skip = !strncmp(s, "dock_align", 10) && s[10 + strspn(s + 10, " \t")] == '=';
            for (const auto *field : fields) {
                auto n = strlen(field);
                if (!strncmp(s, field, n) && s[n + strspn(s + n, " \t")] == '=')
                    skip = true;
            }
            if (skip)
                continue;
            if (!strncmp(s, "[bar]", 5)) {
                if (fputs(line, out) < 0 ||
                    fprintf(out, "dock_align = %d\nrail = %d\n", o.align, o.top >= 2 ? o.top : 0) < 0)
                    return false;
                for (int i = 0; i < PREF_COUNT; i++)
                    if (fprintf(out, "%s = %s\n", fields[i], yes(o.tools[i])) < 0)
                        return false;
                continue;
            }
        }
        bool written = false;
        for (auto &f : scalars) {
            if (strcmp(section, f.section) != 0)
                continue;
            size_t n = strlen(f.key);
            if (strncmp(s, f.key, n) != 0 || s[n + strspn(s + n, " \t")] != '=')
                continue;
            // The dock accepts 16–32 px and its own focus duration. Only a
            // deliberate preset click can replace the live icon-size slider.
            if (upgraded && ((!sizeChosen && !strcmp(f.key, "icon_size")) ||
                             !strcmp(f.key, "focus_minutes") || !strcmp(f.key, "marquee"))) {
                f.done = true;
                break;
            }
            // Keep the dock's own motion settings when the controller starts it again.
            // Selecting a different preset explicitly applies that preset's curve and speed.
            if (upgraded && preserveMotion && (!strcmp(f.key, "style") || !strcmp(f.key, "speed") || !strcmp(f.key, "glass") || !strcmp(f.key, "tint") || !strcmp(f.key, "theme") || !strcmp(f.key, "accent"))) {
                f.done = true;
                break;
            }
            // Once 3.0 has initialized the profile, keep the live global shortcut preference.
            if (upgraded && !strcmp(f.key, "win_key")) {
                f.done = true;
                break;
            }
            char search[64];
            snprintf(search, sizeof(search), "\n%s = ", f.key);
            char *group = strstr(generated, f.section);
            if (!group)
                return false;
            char *start = strstr(group, search);
            if (!start || f.done)
                return false;
            char *end = strchr(++start, '\n');
            if (!end)
                return false;
            if (fwrite(start, 1, end - start + 1, out) != (size_t)(end - start + 1))
                return false;
            f.done = written = true;
            break;
        }
        if (!written && fputs(line, out) < 0)
            return false;
    }
    for (auto &f : scalars)
        if (!f.done)
            return false;
    return !ferror(old) && !ferror(out);
}
