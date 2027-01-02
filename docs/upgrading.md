# Upgrade a game from 0.1.0

Many names changed after 0.1.0, to the words that other engines and Rust use. The tables on this page have every old name and its new one.

Change the version in your `Cargo.toml`, and build. The compiler stops at each old name in your Rust code and your views. These five changes need more care, because a name has a new meaning or the compiler does not see it:

- **`WHITE` is another color.** The soft white is now `OFF_WHITE`, and `WHITE` is the brightest white, which was `PLAIN`. First rename every `WHITE` to `OFF_WHITE`, and then every `PLAIN` to `WHITE`. In a view, `text-white` and `bg-white` still mean the soft white.
- **`Mesh` is another type.** It was the thing that you add faces to, which is now `MeshBuilder`. The finished one was `Solid`, and is now `Mesh`. First rename `Mesh`, and then `Solid`.
- **Scripts and `gcdev.toml` are not compiled.** Change the names in them by hand. For example, a script with the old setting `'still'` does not pause the game, and its screenshots fail.
- **Your own function may be called `pressed`.** Rename only the `pressed(A)` of Porpoise to `just_pressed(A)`.
- **Your scene may have a function `resume` or `reset`.** Every scene now has both. Porpoise calls `resume` when the scene on top closes, and `reset` when the player presses Reset. If yours has the form `fn reset(&self)`, a call reaches Porpoise's own one, which ends the game. The compiler only warns that yours is never used. Give yours another name.

Approved screenshots stay as they are.

`fetch` without a network now returns `FileError::NoNetwork`, and not `NoCard`. If you `match` on a `FileError`, the compiler asks for this case. `player(5)` used to read the controller in port 1, and now stops the game with a message.

The Reset button now [ends the game](console.md#leave-the-game), unless the scene has [its own `reset`](scenes.md#go-to-the-title-when-the-player-presses-reset). Porpoise 0.1.0 does not listen to it.

`write_file` now writes to [the game's own folder](files-and-network.md#where-to-put-the-files), and not to the root of the SD card. `read_file` looks at the root last, after the game's own folder, the disc image and the folder of the program. Move old files into the game's own folder, so that no other file hides them.

In a program that `start_program` started, holding START and Z does nothing. In 0.1.0 it ended the program. If your launcher needs this, call [`start_program_with_back_buttons`](files-and-network.md#start-another-program).

## Saves from 0.1.0

- **The new version loads saves from 0.1.0.** You do not have to change anything.
- **Porpoise 0.1.0 cannot read saves from the new version.** It shows "The save is damaged", and its next `save` replaces that save. So do not give players a build with 0.1.0 again after they used the new one.
- **New saves have [the type of each value](saving.md#change-what-you-save).** `load` returns the default when the type is different. A value from 0.1.0 has no type until your game saves it again, so `load` does not check it.
- **Porpoise asks before it replaces a save that the game has not read.** That happens when [the player changes the card](saving.md#when-the-player-changes-the-card). If your game calls `hide_card_messages`, it has to ask this itself.

## Changes on the screen

- **After `wide_screen(true)`, these three use the whole page:** `keep_on_screen`, `is_off_screen` and `cells_on_screen`. The right edge is then at 853 pixels. In 0.1.0 it stayed at 640. If your game corrects for that itself, remove the correction.
- **`tint` keeps an earlier `fade`.** In 0.1.0 it made the image or model opaque again. If your game relies on that, remove the `fade`.
- **`fade` keeps an earlier `glow` or `only_where_hidden` of a model.** In 0.1.0 the last call won.
- **A billboard needs a `camera` call before it, as a model does.** Without one, the game stops with a message. In 0.1.0 the billboard did not show.
- **`all_vertices` also counts billboards, and meshes that your game builds.** If `porpoise perf` fails, raise this limit in `gcdev.toml` to a little above the number that it shows.

## In a game

| 0.1.0 | Now |
|---|---|
| `Area, area("x")` | `Rect, element_rect("x")` |
| `behind(…)` | `draw_behind(…)` |
| `bend::Bend` | `morph::Morph` |
| `blend(corners, …)` | `quad_gradient(corners, …)` |
| `Camera::angle()` | `Camera::fov()` |
| `Camera::dark()` | `Camera::ambient()` |
| `Camera::middle()` | `Camera::screen_center()` |
| `Camera::on_screen()` | `Camera::world_to_screen()` |
| `Card::Fine` | `CardStatus::Ready` |
| `Card::NotACard` | `CardStatus::WrongDevice` |
| `Card::trouble()` | `CardStatus::message()` |
| `card_trouble_is_mine()` | `hide_card_messages()` |
| `chance(10)` | `one_in(10)` |
| `Colour` | `Color` |
| `Colours` | `Colors` |
| `.colours(…)` | `.colors(…)` |
| `controller_trouble_is_mine()` | `hide_controller_message()` |
| `.corner()` | `.anchor_top_left()` |
| `.cosine()` | `.cos_degrees()` |
| `cut(text, width)` | `truncate(text, width)` |
| `Decimal` | `FloatExt` |
| `.dissolve()` | `.fade_whole()` |
| `.ease(goal, part)` | `.lerp(goal, part)` |
| `glide(part)` | `smoothstep(part)` |
| `.glossy()` | `.reflection_from_alpha()` |
| `GREY` | `GRAY` |
| `Grid::each()` | `Grid::iter()` |
| `Grid::first_hit()` | `Grid::raycast()` |
| `Grid::on_screen()` | `Grid::cells_on_screen()` |
| `Grid::slide()` | `Grid::move_and_slide()` |
| `.growth()` | gone: use `.follow()`, or a formula of your own |
| `Hit { far, square }` | `RayHit { distance, cell }` |
| `html_words()` | `escape_html()` |
| `ink(GOLD)` | `text_color(GOLD)` |
| `Keep` | `Saveable` |
| `Matrix::apply()` | `Matrix::transform_point()` |
| `Matrix::looking()` | `Matrix::look_at()` |
| `Matrix::place()` | `Matrix::position()` |
| `Matrix::stretched()` | `Matrix::scaled()` |
| `Matrix::turn()` | `Matrix::rotate()` |
| `Matrix::turn_back()` | `Matrix::inverse_rotate()` |
| `Matrix::turned()` | `Matrix::rotated()` |
| `Matrix::undo()` | `Matrix::inverse_transform_point()` |
| `menu.note()` | `menu.text()` |
| `menu.pick()` | `menu.select()` |
| `menu.show(n)` | `menu.visible_rows(n)` |
| `menu.slide()` | `menu.slider()` |
| `Mesh` | `MeshBuilder` |
| `Mesh::face_shaded()` | `MeshBuilder::face_with_colors()` |
| `Mesh::face_with()` | `MeshBuilder::face_with_image()` |
| `Mesh::free_face()` | `MeshBuilder::face_with_uvs()` |
| `Model::hit()` | `Model::raycast()` |
| `Model::see_through()` | `Model::transparent()` |
| `music(TUNE)` | `play_music(TUNE)` |
| `NoFile` | `FileError` |
| `NoFile::Full` | `FileError::StorageFull` |
| `NoFile::Missing` | `FileError::NotFound` |
| `NoFile::ThereAlready` | `FileError::AlreadyExists` |
| `NoFile::words()` | `FileError::message()`, or `{}` in a text |
| `on_screen(place)` | `world_to_screen(position)` |
| `Picture` | `Canvas` |
| `Place, place(x, y, z)` | `Vec3, vec3(x, y, z)` |
| `PLAIN` | `WHITE` |
| `Point::mix(), Place::mix()` | `Vec2::lerp(), Vec3::lerp()`; `Color::mix()` stays |
| `Point, point(x, y)` | `Vec2, vec2(x, y)` |
| `pop(part)` | `ease_out_back(part)` |
| `porpoise::colour, bend, picture, smooth, sparks, standing` | `porpoise::color, morph, canvas, antialias, particles, billboard` |
| `pressed(A), player(2).pressed(A)` | `just_pressed(A), player(2).just_pressed(A)` |
| `random_seed(n)` | `set_random_seed(n)` |
| `Ray { from, way }` | `Ray { origin, direction }` |
| `Reading<T>` | `Pending<T>` |
| `Room, .room()` | `EnvironmentMap, .environment()` |
| `.root()` | `.sqrt()` |
| `save::Card, save::card()` | `save::CardStatus, save::card_status()` |
| `save_over_damaged()` | `replace_save()` |
| `Scene::back()` | `Scene::resume()` |
| `Scene::see_through()` | `Scene::is_overlay()` |
| `shape(corners, …)` | `quad(corners, …)` |
| `.shine()` | `.reflection()` |
| `.sine()` | `.sin_degrees()` |
| `Site` | `WebServer` |
| `Site::visit()` | `WebServer::next_request()` |
| `smooth(…)` | `antialias(…)` |
| `Solid` | `Mesh` |
| `Sparks` | `Particles` |
| `Sparks::pull()` | `Particles::gravity()` |
| `.standing(2.0), Standing` | `.billboard(2.0), Billboard` |
| `Stream::heard()` | `Stream::samples_played()` |
| `Stream::is_over()` | `Stream::is_finished()` |
| `Stream::room()` | `Stream::free_samples()` |
| `time()` | `update_count()` |
| `Touch` | `Contacts` |
| `.towards(goal, step)` | `.move_towards(goal, step)` |
| `.turn(degrees)` | `.rotate(degrees)` |
| `.turned(degrees)` | `.rotated(degrees)` |
| `Visit` | `Request` |
| `Visit::answer()` | `Request::respond()` |
| `Visit::go_to()` | `Request::redirect()` |
| `Visit::show()` | `Request::send_html()` |
| `Voice` | `LoopingSound` |
| `Voice::sides()` | `LoopingSound::stereo_volume()` |
| `.where_hidden()` | `.only_where_hidden()` |
| `WHITE` | `OFF_WHITE` |

## In tests

| 0.1.0 | Now |
|---|---|
| `came_back_from("…")` | `with_last_program("…")` |
| `card_work()` | `card_operations()` |
| `controller(2).shakes()` | `controller(2).is_rumbling()` |
| `looks_like("name")` | `matches_screenshot("name")` |
| `scene()` | `scene_name()` |
| `step("…")` | `caption("…")` |
| `the_mut::<Play>()` | `current_scene_mut::<Play>()` |
| `the::<Play>()` | `current_scene::<Play>()` |
| `.to_be_above()` | `.to_be_greater_than()` |
| `.to_be_below()` | `.to_be_less_than()` |
| `.to_be_near()` | `.to_be_close_to()` |

## In views

| 0.1.0 | Now |
|---|---|
| `<pick>` | `<select>` |
| `text-grey, bg-grey, border-grey` | `text-gray, bg-gray, border-gray` |

## In build.rs

| 0.1.0 | Now |
|---|---|
| `assets_and()` | `assets_with()` |
| `assets.colours(), Geometry::colours, Triangle::colour` | `assets.colors(), Geometry::colors, Triangle::color` |
| `pack()` | `pack_samples()` |
| `Sound::repeat_from` | `Sound::loop_start` |
| `Sound::tracks` | `Sound::channels` |
| `Texture::levels` | `Texture::mip_levels` |
| `Texture::quick` | `Texture::nearest_mipmap` |
| `Texture::sharper` | `Texture::lod_bias` |
| `Texture::slanted` | `Texture::anisotropy` |

## In scripts and gcdev.toml

| 0.1.0 | Now |
|---|---|
| `corners` in `gcdev.toml` | `all_vertices` |
| `gc.frames_(30)` | `gc.wait_frames(30)` |
| `gc.lean(x, y)` | `gc.tilt_stick(x, y)` |
| `gc.look('name')` | `gc.match_screenshot('name')` |
| `gc.play_for(1)` | `gc.wait_seconds(1)` |
| `gc.pull('R')` | `gc.pull_trigger('R')` |
| `gc.push(x, y, frames)` | `gc.push_stick(x, y, frames)` |
| `gc.wait_rest()` | `gc.wait_paused()` |
| `'still'` in `ARGS` | `'pause_after'` |
