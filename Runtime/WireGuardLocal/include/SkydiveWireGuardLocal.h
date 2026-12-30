#include <stdbool.h>
#include <stdint.h>
void *skydive_wg_start(const uint8_t *server_private, const uint8_t *client_public);
bool skydive_wg_running(const void *handle);
void skydive_wg_stop(void *handle);
bool skydive_wg_tunnel_port_guard(uint16_t port, uint64_t token, bool open);
