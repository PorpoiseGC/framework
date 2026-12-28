# Views

A view describes a screen with tags, and Porpoise finds the place for everything, moves between the buttons and draws it. If you know Blade and Tailwind, you know most of it already. The sample `elements` shows every tag, and `card-manager` and `music-player` are whole programs that use them.

![A page named Buttons with five of them: Right is chosen and has a light bar, and Open the door is grey](../games/elements/flows/approved/looks/buttons.png)

A view can stand in the Rust file or in a file of its own. Both can do the same, and one program can use both.

## In a file of its own

The view goes in the folder `views` of the program, here as `views/songs.blade`:

```blade,songs
{{-- The list of songs. --}}
<column class="px-10 py-8 gap-4">
    <title>{{ self.names.len() }} songs</title>

    <column class="flex-1 overflow-y-auto">
        @forelse (self.names.iter().enumerate() as (number, name))
            <button class="justify-start" @press="self.play(number)">{{ name }}</button>
        @empty
            <text class="text-center text-grey">There are no songs on this card</text>
        @endforelse
    </column>
</column>
```

The scene says when to show it:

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

Porpoise asks for the view after each update, so it always shows how things are now. Nothing has to be told that a value changed.

What stands in `{{ }}`, in `@if ( )` and after `:name=` is Rust, and it can use everything that the scene can: `self`, and also the names that you made with `let` before `view_file!`. For your editor, let `*.blade` be HTML. In VS Code: `"files.associations": { "*.blade": "html" }`.

## In the Rust file

```rust,scene
#[derive(Default)]
struct Door {
    is_open: bool,
}

impl Scene for Door {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column class="items-center justify-center gap-4">
            if self.is_open { "It is open" } else { "It is shut" }
            <button @press={self.is_open = !self.is_open}>"Try the handle"</button>
        </column>);
    }
}
```

| | In a `.blade` file | In `view!` |
|---|---|---|
| Words | `Score {{ self.score }}` | `"Score {self.score}"` |
| Three digits | `{{ self.score:03 }}` | `"{self.score:03}"` |
| A condition | `@if (a) … @elseif (b) … @else … @endif` | `if a { … } else if b { … } else { … }` |
| For each | `@foreach (files as file) … @endforeach` | `for file in files { … }` |
| When there are none | `@forelse … @empty … @endforelse` | `if files.is_empty() { … }` |
| One of several | `@match (x) @case (Some(y)) … @endmatch` | `match x { Some(y) => { … } }` |
| A value for a tag | `:src="LAMP"` | `src={LAMP}` |
| When it is pressed | `@press="self.play()"` | `@press={self.play()}` |
| Words inside code | `@press="self.say('hello')"` | `@press={self.say("hello")}` |
| Your own tag | `<x-song-row :song="song" />` | `<SongRow song={song} />` |
| Remarks | `{{-- … --}}` | `// …` |

Which one? A screen of its own reads best as a file: the scene then only has what happens, and the file only what it looks like. For a few lines, such as a small part that is used again, `view!` saves you a file.

## The tags

| Tag | What it is |
|---|---|
| `<column>` | its parts stand below each other |
| `<row>` | its parts stand side by side |
| `<stack>` | its parts lie on top of each other |
| `<text>` | words with classes of their own. Words can also stand right in a box |
| `<title>` | large words in the middle, in the accent colour |
| `<image :src="LAMP" />` | a picture from `assets` |
| `<space />` | nothing. With `flex-1` it pushes other things away, and with a name you can draw in it |
| `<button>` | can be chosen, and `@press` says what happens then |
| `<toggle>`, `<slider>`, `<pick>` | change a value |
| `<slot />` | in a tag of your own: here comes what stands inside it |

Every tag can have `class`, `@class` and `name`. In `@class` each class has a condition: `@class(['text-gold' => self.is_best])`, or in `view!` `@class(["text-gold" => self.is_best])`.

## Buttons

The stick and the D-pad go to the nearest button in their direction, and A presses it. You do not have to say which button is beside which.

```blade
<row class="gap-4">
    <button autofocus @press="self.lives += 1">One more</button>
    <button :disabled="self.lives == 0" @press="self.lives -= 1">One less</button>
</row>
```

`autofocus` is where the controller starts. A button that is `disabled` is grey and is passed. `ui.sounds(STEP, CHOOSE)` before the view makes all of it heard, `ui.focused()` is the number of the chosen button, and `ui.key(page)` lets the controller start again when `page` changes, such as for tabs.

A call such as `self.open(number)` waits until the whole view is done, so it may change anything, also the list that the view was just going through. Other code, such as `self.lives += 1`, runs at once.

## Values

```blade
<column class="w-[400] gap-1">
    <toggle :value="&mut self.music" @change="log!('music')">Music</toggle>
    <slider :value="&mut self.volume" min="0" max="10">Volume</slider>
    <pick :value="&mut self.level" :options="&['Easy', 'Hard']">Level</pick>
</column>
```

![A page with a toggle, a slider and a pick, each with its value](../games/elements/flows/approved/looks/values.png)

Left and right change them, and A does too for a toggle and a pick. `value` is a `bool`, an `i32` and a `usize`. Give it a `Saved` value, such as `MUSIC_ON`, and the memory card remembers it.

## Classes

They are the words of Tailwind, for what a GameCube can do. Numbers are steps of 4 dots, so `p-4` is 16 dots, and `p-[10]` is exactly 10. The picture is 640 by 480 dots.

| | |
|---|---|
| Room inside | `p-4` `px-4` `py-4` `pl-4` `pt-4` `pr-4` `pb-4` |
| Room between parts | `gap-2` |
| Size | `w-40` `h-10` `w-[300]` `w-full` `w-1/2` |
| All room that is left | `flex-1`, or `grow` to start from its own size |
| Along the box | `justify-start` `justify-center` `justify-end` `justify-between` |
| The other way | `items-start` `items-center` `items-end` `items-stretch` |
| Words | `text-left` `text-center` `text-right` `text-sm` `text-base` `text-4xl` `font-(MY_FONT)` |
| Words that are too long | `truncate` ends them in dots. Without it they take more lines |
| Colour | `text-gold` `bg-night` `border-red`, and see-through: `bg-white/10` |
| Another colour | `bg-[#181c30]`, or a constant of yours: `bg-(SHADE)` |
| Lines | `border` `border-2` `border-b` `border-t-3` |
| A list that scrolls | `overflow-y-auto` |
| While it is chosen | `focus:bg-gold` |
| While it is switched off | `disabled:text-red` |

The colours are the ones of Porpoise: `white black grey night red orange gold green blue sky purple pink brown`, and `accent`, the [program's own](pictures.md). What is inside a box has the same letters and the same colour of words, until it says something else.

There are no margins: use `gap` on the box around it. A word that does not exist is a mistake, and the message says which one you may have meant.

## Tags of your own

A tag of your own is a struct with a `view`. Its values are the attributes.

```blade,card
<column class="p-4 border border-white/20">
    <text class="pb-2 text-sky">{{ self.title }}</text>
    <slot />
</column>
```

```rust,scene,show=shop
struct Card {
    title: &'static str,
}

impl Card {
    fn view(self, ui: &mut Ui, slot: impl FnOnce(&mut Ui)) {
        view_file!(ui, "card");
    }
}

/// Without a `<slot />` it is one word less, and with `@press` it says whether it was pressed.
struct BigButton {
    words: &'static str,
}

impl BigButton {
    fn view(self, ui: &mut Ui) -> bool {
        let mut pressed = false;
        view!(ui, <button class="h-16 border" @press={pressed = true}>"{self.words}"</button>);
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
                <BigButton words="Find one" @press={self.coins += 1} />
            </Card>
        </column>);
    }
}
```

![A box with a thin line around it, the word Shop, the number of coins, and a button that says Find one](pictures/shop.png)

In a view file the same two are `<x-card title="Shop">` and `<x-big-button words="Find one" @press="self.coins += 1" />`.

## Something that you draw yourself

Keep a place free, give it a name, and draw there. The view is drawn first, and `draw` comes on top of it.

```rust,scene
struct Radio {
    loud: f32,
}

impl Scene for Radio {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column class="p-10 gap-4">
            <title>"Radio"</title>
            <space name="meter" class="h-8 bg-white/10" />
        </column>);
    }

    fn draw(&self) {
        let place = area("meter");
        rectangle(place.x, place.y, place.width * self.loud, place.height, GREEN);
    }
}
```

## While you work

`porpoise dev NAME` also looks at the folder `views`. Save a view, and less than a second later the running program shows it, on the same screen and with the same values.

A mistake is shown where you made it, also in a view file:

```text
error: no field `naems` on type `&mut Songs`
 --> games/jukebox/views/songs.blade:6
  |
6 |         @forelse (self.naems.iter().enumerate() as (number, name))
  |                        ^^^^^ unknown field
   = help: a field with a similar name exists: `names`
```

Tests see a view as the player does:

```rust,tests
#[derive(Default)]
struct Counter {
    count: u32,
}

impl Scene for Counter {
    fn view(&mut self, ui: &mut Ui) {
        view!(ui, <column><button @press={self.count += 1}>"Counted {self.count}"</button></column>);
    }
}

it!("counts", {
    start(Counter::default());
    press(A);
    see("Counted 1");
});
```

## View, menu or draw?

- **`menu`** for a list of rows, such as a pause menu. It is the shortest.
- **`view`** for everything else that is made of words, boxes and buttons.
- **`draw`** for the game itself, and for a few words on top of it, such as a score.

A scene can have all three. A view becomes Rust code while the program is built, so the console never reads a tag or a class. A program without views is not one byte larger for them.
