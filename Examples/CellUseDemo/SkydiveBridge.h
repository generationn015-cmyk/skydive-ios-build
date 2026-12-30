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

// Native code acquires this exact port only after authenticated Pair Verify and
// listener negotiation. The callback never takes addresses, keys or payloads.
typedef bool (*skydive_tunnel_port_guard_t)(uint16_t port, uint64_t token, bool open);
void dh_set_local_tunnel_port_guard(skydive_tunnel_port_guard_t guard);
bool skydive_wg_tunnel_port_guard(uint16_t port, uint64_t token, bool open);
static inline void skydive_wg_register_tunnel_guard(void) {
    dh_set_local_tunnel_port_guard(skydive_wg_tunnel_port_guard);
}
