// Pitypleasure engine, C interface for Swift (see apps/apple/rust/src/lib.rs).
#pragma once
#include <stdbool.h>
#include <stdint.h>

typedef struct PityDevice PityDevice;

/// Open the folder holding state.txt and blocklist.txt. Never returns NULL.
PityDevice *pity_open(const char *dir);
void pity_close(PityDevice *device);

/// 0 allow, 1 block, 2 SafeSearch name (allowed; Screen Time keeps search safe), 3 no such name.
int32_t pity_decide(PityDevice *device, const char *host);

/// Same commands as the desktop "pity" tool. Reply: "ok|wait|err\n" + words.
/// Free the result with pity_free_string.
char *pity_command(PityDevice *device, const char *line);
void pity_free_string(char *s);

bool pity_may_remove(PityDevice *device);
bool pity_accept_list(PityDevice *device, const char *text);
/// Re-read state.txt and blocklist.txt (the filter does this when the app changes them).
void pity_reload(PityDevice *device);
