#ifndef STORYLOOM_MOBILE_H
#define STORYLOOM_MOBILE_H
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
/* One session per thread. Serialize all calls on the app UI thread.
 * Call sl_input_buffer before every operation, copy len bytes, then execute.
 * Copy output before any subsequent call. Never retain or free either pointer.
 * 0 demo, 1 advance, 2 choose(arg), 3 rollback, 4 checkpoint JSON,
 * 5 restore checkpoint JSON, 6 restart, 7 import project JSON,
 * 8 asset by UTF-8 key, 9 state snapshot. 23 export local profile JSON,
 * 24 import exact-scope local profile, 25 replay unlocked memory (arg=index),
 * 26 return to active playthrough. Profile data never enters save journals.
 * Status 0 success, 1 error. */
uint8_t *sl_input_buffer(size_t len);
uint32_t sl_execute(uint32_t op, uint32_t arg);
const uint8_t *sl_output_ptr(void);
size_t sl_output_len(void);
#ifdef __cplusplus
}
#endif
#endif
