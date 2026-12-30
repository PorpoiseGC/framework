/* The way into the game's code: its table of scenes. New code for a running game has a copy of this at its very start. */
extern const char game_scenes[];
const void *const game_patch __attribute__((section(".entry"))) = game_scenes;
