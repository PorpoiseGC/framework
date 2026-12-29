# Upgrade a game from 0.1.0

Many names changed after 0.1.0, to the words that other engines and Rust use. What they do is the same. Only the names below changed.

Let the new version into your `Cargo.toml` and build. The compiler stops at each old name in your Rust code and your views, and this page says what it is called now. Four things need your own eyes, because nothing stops there:

- **`WHITE` still compiles, but is another color.** It was a soft white, and is now the brightest one. Rename every `WHITE` to `OFF_WHITE` first, and only then every `PLAIN` to `WHITE`. In a view, `text-white` and `bg-white` keep the soft white they had.
- **Scripts and `gcdev.toml` are not compiled.** Rename in them by hand. A script that still says `'still'` never holds, and its screenshots fail.
- **`pressed` may be a name of your own too.** The compiler finds every use of Porpoise's `pressed(A)`, but not in comments, in text or where your own function has that name. For "is it down", there is still `held(A)`.
- **A scene with its own `fn resume(&self)`** now calls Porpoise's empty `resume` instead, because every scene has that one. The compiler only warns that yours is never used. Give yours another name.

`Mesh` also has a new meaning: it was the thing that you build, and is now the finished one, which was `Solid`. The compiler finds these.

What a game saved with 0.1.0 still loads, and approved screenshots stay right. New saves also have the [type of each value](saving.md#when-a-value-changes-its-type), so a game that still uses 0.1.0 cannot read them. And Porpoise now [asks the player](saving.md#when-the-player-changes-the-card) before it writes over a save that the game has not read.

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
