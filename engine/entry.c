/* The way in to the game's code. New code sent to a running program brings its own copy of this, at its very start. */
extern const char game_scenes[];
const void *const game_patch __attribute__((section(".entry"))) = game_scenes;
