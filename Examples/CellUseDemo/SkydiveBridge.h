#import "SkydiveAudio.h"
#include <stdbool.h>
#include <stdint.h>

// Fixed app choices only, served by the current paired screenshot loop.
uint64_t skydive_launch_begin(uint32_t target);
int32_t skydive_launch_poll(uint64_t request, bool clear);
bool skydive_launch_available(void);
int32_t skydive_launch_ms(uint64_t request, bool service);

// Local-only authenticated WireGuard peer (external edition only).
void *skydive_wg_start(const uint8_t *server_private, const uint8_t *client_public);
bool skydive_wg_running(const void *handle);
void skydive_wg_stop(void *handle);
