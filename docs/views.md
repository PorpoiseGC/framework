# Views

Build menus, forms and lists with tags and classes, as you do with HTML and Tailwind. The [views reference](api/views.md) lists the functions, and the sample [elements](samples.md) shows every tag.

A view is a function of a [scene](scenes.md). Tags are boxes, and the classes on them set size, space and color:

```rust,scene,show=view
#[derive(Default)]
struct Door {
    is_open: bool,
}

impl Scene for Door {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column class="items-center justify-center gap-4">
            <title>"The door"</title>
            if self.is_open { "It is open" } else { "It is closed" }
            <button class="bg-blue/40" @press={self.is_open = !self.is_open}>"Try the handle"</button>
        </column>);
    }
}
```

Reference: [`view!`](api/views.md#view)

![The title The door in gold, the text It is closed, and a blue button that says Try the handle](pictures/view.png)

To see it, put the scene first in `scenes!`, and press A. Porpoise builds the view again after each [update](glossary.md#update). So change a field, and the screen shows the new value. The first tag always fills the whole screen.

For a plain list of rows, a [menu](menus.md) is shorter.

## Find the tag for an HTML element

| In HTML with Tailwind | In a view |
|---|---|
| `<div class="flex flex-col">` | `<column>` |
| `<div class="flex items-center">` | `<row>` |
| elements on top of each other, with `absolute` | `<stack>` |
| `<p>`, `<span>` | `<text>`, or text without a tag |
| `<h1>` | `<title>`: large, centered, in the [accent color](drawing.md#colors) |
| `<img src="ship.png">` | `<image src={SHIP} />`, with an image from [assets](assets.md) |
| `<button onclick="…">` | `<button @press={…}>` |
| `<input type="checkbox">` | `<toggle value={&mut self.music}>` |
| `<input type="range">` | `<slider value={&mut self.volume} min="0" max="10">` |
| `<select>` with `<option>` | `<select value={&mut self.level} options={&["Easy", "Hard"]}>` |
| an empty `<div>` | `<space />` |

Some things differ from a browser:

- **There is no mouse.** The stick or the D-pad moves from button to button, and A presses. Write `focus:` in place of `hover:`.
- **There are no margins and no breakpoints.** Use `gap` on the box around the elements. The [size of the screen](drawing.md#draw-an-image) is always the same.

A class that is not under [Classes](#classes) stops the build, and the message suggests another.

## Put a view in its own file

A large view is easier to read in a file. Save this one as `views/songs.blade`, in the folder `views` beside `src`. The syntax is that of Laravel's Blade:

```blade,songs
{{-- The list of songs. --}}
<column class="px-10 py-8 gap-4">
    <title>{{ self.names.len() }} songs</title>

    <column class="flex-1 overflow-y-auto">
        @forelse (self.names.iter().enumerate() as (number, name))
            <button class="justify-start" @press="self.play(number)">{{ name }}</button>
        @empty
            <text class="text-center text-gray">There are no songs on this card</text>
        @endforelse
    </column>
</column>
```

Then show the file with `view_file!`:

```rust,scene
#[derive(Default)]
struct Songs {
    names: Vec<String>,
}

impl Songs {
    fn play(&mut self, number: usize) {
        log!("play {}", self.names[number]);
    }
}

impl Scene for Songs {
    fn view(&mut self, ui: &mut Ui) {
        view_file!(ui, "songs");
    }
}
```

Reference: [`log!`](api/scenes.md#log), [`view_file!`](api/views.md#view_file)

The file can use `self` and your variables. While `porpoise dev` runs, save the file, and the screen changes about a second later.

The other examples on this page use the syntax of files. In `view!`, a few things are written in another way:

| | In a file | In `view!` |
|---|---|---|
| Text with a value | `Score {{ self.score }}` | `"Score {self.score}"` |
| Condition | `@if (a) … @else … @endif` | `if a { … } else { … }` |
| Loop | `@foreach (files as file) … @endforeach` | `for file in files { … }` |
| Rust value for an attribute | `:src="SHIP"` | `src={SHIP}` |
| Action | `@press="self.play()"` | `@press={self.play()}` |
| Your own tag | `<x-song-row :song="song" />` | `<SongRow song={song} />` |

What is in `{{ }}`, in `@if ( )` and in an attribute that starts with `:` or `@` is Rust code. For a text inside an attribute, use single quotes: `@press="self.say('hello')"`. For the character @ alone, write `@@`.

## Buttons

`@press` runs Rust code when the player presses A on the button:

```blade
<row class="gap-4">
    <button autofocus @press="self.lives += 1">One more</button>
    <button :disabled="self.lives == 0" @press="self.lives -= 1">One less</button>
</row>
```

- `autofocus` marks the button that is chosen when the screen opens. Without it, that is the first one.
- A `disabled` button is gray, and the stick skips it.
- A single call such as `self.open(number)` runs after the whole view is built. So it may change the list that a loop is going through. Any other code runs at once, and the rest of the view already shows the change.

Before `view!` or `view_file!`, you can call these functions of `ui`:

| Call | What it does |
|---|---|
| `ui.sounds(STEP, CHOOSE)` | plays the first sound when the player moves, or changes a slider or a select. Plays the second for a button and a toggle |
| `ui.focused()` | returns the number of the chosen button, from 0 |
| `ui.key(page)` | starts at the first button again when `page`, a `usize`, changes. Use it for tabs |

## Toggles, sliders and choices

These tags change a value with left and right. A also switches a toggle and goes to the next choice of a select:

```blade
<column class="w-[400] gap-1">
    <toggle :value="&mut self.music" @change="log!('music')">Music</toggle>
    <slider :value="&mut self.volume" min="0" max="10">Volume</slider>
    <select :value="&mut self.level" :options="&['Easy', 'Hard']">Level</select>
</column>
```

![A page with a toggle, a slider and a select, each with its value at the right](pictures/view-values.png)

The value of a toggle is a `bool`, of a slider an `i32`, and of a select a `usize` that counts from 0. `@change` runs code when the value changes.

To keep the value on the memory card, give the tag a [`Saved`](saving.md) value such as `:value="MUSIC_ON"`. [Set the volume](sound.md#set-the-volume) has a complete example.

## Scroll a long list

Put `overflow-y-auto` on a `<column>` with a limited height, such as `flex-1` or `h-[200]`. The list follows the chosen button and shows only whole rows. The [file above](#put-a-view-in-its-own-file) has one.

## Make your own tag

A tag of your own is a struct with a function `view`. Its fields are the attributes. This view file shows a card, and `<slot />` is the place for what is inside the tag:

```blade,card
<column class="p-4 border border-white/20">
    <text class="pb-2 text-sky">{{ self.title }}</text>
    <slot />
</column>
```

`Card` uses that file. `BigButton` has no slot, and returns whether it was pressed, so that it can have `@press`:

```rust,scene,show=shop
struct Card {
    title: &'static str,
}

impl Card {
    fn view(self, ui: &mut Ui, slot: impl FnOnce(&mut Ui)) {
        view_file!(ui, "card");
    }
}

struct BigButton {
    label: &'static str,
}

impl BigButton {
    fn view(self, ui: &mut Ui) -> bool {
        let mut pressed = false;
        view!(ui, <button class="h-16 border" @press={pressed = true}>"{self.label}"</button>);
        pressed
    }
}

#[derive(Default)]
struct Shop {
    coins: u32,
}

impl Scene for Shop {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column class="p-10">
            <Card title="Shop">
                "You have {self.coins} coins"
                <BigButton label="Find one" @press={self.coins += 1} />
            </Card>
        </column>);
    }
}
```

Reference: [`view_file!`](api/views.md#view_file), [`view!`](api/views.md#view)

![A box with a thin border, the heading Shop, the text You have 0 coins, and a button that says Find one](pictures/shop.png)

In a view file, write the same tags as `<x-card title="Shop">` and `<x-big-button label="Find one" @press="self.coins += 1" />`.

## Draw inside a view

Porpoise draws the view first and then calls `draw`, so your drawing is on top. To leave space for a drawing, write `<space name="meter" class="h-8" />`. In `draw`, [`element_rect("meter")`](api/views.md#element_rect) returns its position and size in pixels. If no element has this name, all four numbers are 0, and `porpoise dev` shows the names that exist.

## Classes

A number counts steps of 4 pixels, as in Tailwind: `p-4` is 16 pixels. `p-[10]` is exactly 10 pixels.

| For | Classes |
|---|---|
| Padding | `p-4` `px-4` `py-4` `pl-4` `pt-4` `pr-4` `pb-4` |
| Space between elements | `gap-2` |
| Size | `w-40` `h-10` `w-[300]` `w-full` `w-1/2` |
| Fill the space that is left | `flex-1`, or `grow` to start from its own size |
| Position along a row or column | `justify-start` `justify-center` `justify-end` `justify-between` |
| Position across it | `items-start` `items-center` `items-end` `items-stretch` |
| Text alignment | `text-left` `text-center` `text-right` |
| Font | `text-sm` `text-base` `text-4xl`, or `font-(MY_FONT)` for [your own](making-assets.md#letters) |
| Long text | `truncate` ends it with three dots. Without it, the text continues on the next line |
| Color | `text-gold` `bg-night` `border-red` |
| Other colors | `bg-[#181c30]`, or `bg-(SHADE)` for a constant in your code |
| Opacity | `bg-white/10` is 10% opaque. It works on every color |
| Border | `border` `border-2` `border-b` `border-t-3`, in pixels |
| Scrolling | `overflow-y-auto` |
| Only while chosen | `focus:bg-gold` |
| Only while disabled | `disabled:text-red` |

- The colors are `white`, `black`, `gray`, `night`, `red`, `orange`, `gold`, `green`, `blue`, `sky`, `purple`, `pink`, `brown` and `accent`.
- Font, text color and text alignment also apply to everything inside a box.
- A text color on an `<image>` tints it.
- In a `<stack>`, `justify-…` sets the horizontal position and `items-…` the vertical one.
- Buttons, toggles, sliders and selects start with `px-5 h-[34] focus:bg-white/10 focus:text-accent`. Your own classes replace these.

To use a class only sometimes, write `@class` with a condition: `@class(['text-gold' => self.is_best])` in a file, and `@class(["text-gold" => self.is_best])` in `view!`.

## Find a mistake in a view

The compiler shows the file and the line of a mistake, also in a view file. The message about a wrong field also names the fields that are similar.
