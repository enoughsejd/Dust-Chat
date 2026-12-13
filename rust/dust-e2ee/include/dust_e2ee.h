#ifndef DUST_E2EE_H
#define DUST_E2EE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Stable ABI metadata. No cryptographic API is exposed yet. */
uint32_t dust_e2ee_abi_version(void);
uint32_t dust_e2ee_core_version(void);

#ifdef __cplusplus
}
#endif

#endif /* DUST_E2EE_H */
