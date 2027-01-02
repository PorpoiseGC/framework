"""The contents of docs/api: its pages, the source files of each, and the order of the names. tool/api_docs.py makes the pages.

A new public name needs a line here. Methods stand with their type, so only the type is named."""
from typing import NamedTuple


class Page(NamedTuple):
    file: str
    title: str
    guide: tuple        # the page that teaches it: its title and its file in docs
    sources: list       # in crates/porpoise/src
    hidden: str         # public in Rust, but of no use to a game. `Port.was` is one field or method
    groups: dict        # a task of the reader, and the names for it


# The comments of these pages do not follow docs/writing.md yet, so api_docs.py accepts them. Take a page out when you rewrite its comments, and add none.
NOT_REWRITTEN = set('''
'''.split())

PAGES = [
    Page('scenes', 'Scenes', ('Scenes', 'scenes.md'), ['scene/mod.rs'], 'Scenes Entry', {
        'Write a scene': 'Scene scenes!',
        'Go to another scene': 'go fade_to open close quit',
        'Measure time': 'every update_count',
        'Write to the terminal': 'log!',
    }),
    Page('controllers', 'Controllers', ('Controllers', 'controllers.md'), ['input.rs'], 'Inputs Port.was Port.held', {
        'Read the first controller': 'just_pressed held stick c_stick trigger_left trigger_right Button',
        'Move through a menu or a grid': 'menu_x menu_y',
        'Make a controller rumble': 'rumble rumble_player',
        'Read any controller': 'player Port',
        'Check for a missing controller': 'connected hide_controller_message',
    }),
    Page('menus', 'Menus', ('Menus', 'menus.md'), ['menu.rs'], '', {'Make a menu': 'Menu'}),
    Page('views', 'Views', ('Views', 'views.md'), ['view/mod.rs', 'view/focus.rs'], '', {
        'Describe a screen': 'view! view_file! Ui',
        'Draw inside a view': 'Rect element_rect',
    }),
    Page('words', 'Text', ('Text', 'text.md'), ['graphics/text.rs'], 'Letter Pen letter chosen_font write lines small_words', {
        'Draw text': 'text! right! center! center_at! title! paragraph',
        'Choose the font and the color': 'font text_color',
        'Measure and shorten text': 'truncate Font',
    }),
    Page('shapes', 'Shapes and screen', ('Drawing', 'drawing.md'), ['graphics/shapes.rs'], '', {
        'Draw shapes': 'rectangle circle line polygon quad gradient quad_gradient',
        'Change the whole screen': 'background dim accent scroll draw_behind',
        'Support wide TVs': 'wide_screen page_width',
    }),
    Page('colors', 'Colors', ('Drawing', 'drawing.md'), ['graphics/color.rs'], '', {'Make a color': 'rgb Color', 'Use a named color': 'CONSTANTS'}),
    Page('pictures', 'Pictures', ('Drawing', 'drawing.md'), ['graphics/image.rs', 'graphics/mod.rs', 'graphics/canvas.rs', 'graphics/billboard.rs', 'graphics/particles.rs'], 'Drawable Billboard', {
        'Draw a file from assets': 'assets! draw Image Sprite',
        'Draw particles': 'Particles',
        'Paint a picture while the game runs': 'Canvas',
    }),
    Page('models', 'Models', ('3D', '3d.md'), ['graphics/model.rs', 'graphics/hit.rs', 'graphics/morph.rs'], 'Shape Colors Poses hit_on seen_from', {
        'Draw a model': 'Model',
        'Reflect the surroundings': 'EnvironmentMap',
        'Animate a model': 'Morph',
    }),
    Page('meshes', 'Meshes', ('3D', '3d.md'), ['graphics/mesh.rs'], '', {'Build a model while the game runs': 'MeshBuilder', 'Draw a mesh': 'Mesh'}),
    Page('camera', 'Camera and light', ('3D', '3d.md'), ['graphics/camera.rs', 'graphics/antialias.rs'], 'View Light Antialias of', {
        'Set the camera and the lights': 'camera Camera',
        'Find what is at a point on the screen': 'ray_through world_to_screen Ray',
        'Smooth the edges': 'antialias',
    }),
    Page('graphics-chip', 'The graphics chip', ('Custom graphics', 'graphics-chip.md'), ['graphics/gx/mod.rs', 'graphics/gx/names.rs', 'graphics/gx/memory.rs'], '', {
        'Draw with your own settings': 'draw Gx wait',
        'Send vertices': 'Vertices Primitive Attribute Input Size ColorSize Slot',
        'Keep data for the chip': 'Buffer Plain Texture texture_bytes TextureFormat Wrap Filter DisplayList',
        'Set the light': 'Light Channel From Diffuse Attenuation',
        'Make the color of a pixel': 'Raster ColorIn AlphaIn Combine Op Bias Scale Register Mode Konst Part',
        'Move a texture with another': 'Indirect IndirectFormat IndirectBias IndirectMatrix IndirectWrap Source',
        'Finish a pixel': 'Test Join Factor Cull Fog PointTexture',
        'Count pixels': 'pixels',
    }),
    Page('performance', 'Performance', ('Performance', 'performance.md'), ['performance.rs', 'task.rs'], 'Performance', {
        'See how long a frame takes': 'show_frame_stats frame_stats FrameStats Limit last_frame FrameTimes',
        'Find what is slow': 'zone zones Zone count_pixels log_slow_frames slow_frames',
        'Do more in a frame': 'overlap_frames spawn Task',
    }),
    Page('sound', 'Sound', ('Sound and music', 'sound.md'), ['sound/mod.rs', 'sound/looping_sound.rs', 'sound/tone.rs', 'sound/track.rs', 'sound/samples.rs', 'sound/stream.rs'], 'Channel Start Voices late silence', {
        'Play sounds and music': 'play play_with play_music stop_music stop_sound is_playing sound_volume music_volume lower_music Sound', 'Pause sounds': 'pause_sounds resume_sounds',
        'Keep a sound playing and change it': 'LoopingSound',
        'Set how a sound is heard, and from where': 'Tone play_as all_sounds',
        'Choose the speakers': 'Speakers speakers set_speakers',
        'Play long music from a file': 'Track',
        'Play sounds that the game made': 'Samples',
        'Make sound while the game runs': 'Stream',
        'See how busy the sound chip is': 'chip_load ChipLoad recoveries',
    }),
    Page('saving', 'Saving', ('Save progress', 'saving.md'), ['storage/save.rs', 'storage/saveable.rs'], 'Store Label Setting read match_screenshot tell write', {
        'Save and load a value': 'save load Saved',
        'Show problems with the memory card yourself': 'card_status CardStatus card_is_busy hide_card_messages save_again read_again replace_save',
        'Save a type of your own': 'Saveable TypeName',
    }),
    Page('files', 'Files on an SD card', ('Files and network', 'files-and-network.md'), ['storage/files.rs'], '', {
        'Read and write files': 'read_file read_part read_folder write_file',
        'Wait for the result': 'Pending FileError',
    }),
    Page('memory-cards', 'Memory cards', ('Files and network', 'files-and-network.md'), ['storage/cards.rs'], '', {'Manage the files of a memory card': 'read_card copy_to_other_slot delete Slot CardList CardFile'}),
    Page('network', 'Network', ('Files and network', 'files-and-network.md'), ['net/mod.rs'], '', {'Fetch a page': 'fetch', 'Serve a website': 'WebServer Request escape_html'}),
    Page('programs', 'Other programs', ('Files and network', 'files-and-network.md'), ['storage/programs.rs'], '', {'Start another program': 'start_program start_program_with_back_buttons last_program'}),
    Page('grids', 'Grids', ('Tile maps', 'tile-maps.md'), ['grid.rs'], '', {'Make and read a grid': 'Grid', 'Read the result of a collision': 'Contacts RayHit'}),
    Page('numbers', 'Math and random numbers', ('Movement and math', 'movement.md'), ['math/mod.rs', 'math/exact.rs', 'math/number.rs', 'math/vec2.rs', 'math/vec3.rs', 'math/matrix.rs', 'random.rs', 'list.rs'], 'Range Number', {
        'Work with points on the screen': 'vec2 Vec2',
        'Work with positions in a 3D world': 'vec3 Vec3 Matrix',
        'Get random numbers': 'random one_in set_random_seed',
        'Calculate with decimals': 'FloatExt smoothstep ease_out_back',
        'Calculate with radians': 'sin cos atan2 exp pow',
        'Change a list': 'List',
    }),
    Page('testing', 'Testing', ('Tests', 'testing.md'), ['testing/mod.rs', 'testing/on_the_mac.rs', 'testing/world.rs', 'testing/hands.rs', 'testing/look.rs', 'testing/expect.rs'], '', {
        'Write a test': 'it! start wait restart updates_per_frame',
        'Use the first controller': 'press hold release push_stick push_c_stick pull_triggers without_controller',
        'Use any controller': 'controller Controller',
        'Press the Reset button': 'press_reset',
        'Check the screen': 'see dont_see screen count matches_screenshot caption',
        'Check the sound': 'hear times_heard hear_music streamed',
        'Check values and scenes': 'expect Expect current_scene current_scene_mut scene_name',
        'Set up cards and files': 'with_card insert_other_card with_file with_card_files with_card_work_failing card_operations',
        'Set up the network': 'with_page without_network visit send_form page',
        'Test a launcher': 'with_last_program started_program',
    }),
]

SCRIPTS = {
    'Use the controller': 'press push_stick',
    'Wait': 'wait_seconds wait_frames wait_scene',
    'Check the screen': 'see dont_see',
    'Compare with approved pictures': 'match_screenshot tap tilt_stick pull_trigger wait_paused',
}
