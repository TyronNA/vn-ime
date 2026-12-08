#include <stdbool.h>
#include <stdint.h>
typedef struct Engine Engine;
Engine *ime_new(void);
void ime_free(Engine *e);
char *ime_key(Engine *e, uint32_t c);
char *ime_backspace(Engine *e);
char *ime_commit(Engine *e);
char *ime_raw(Engine *e);
bool ime_is_empty(Engine *e);
void ime_str_free(char *s);
