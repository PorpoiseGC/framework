"""Makes Dolphin work as much like the console as it can at full speed. By default it takes shortcuts, which can hide a mistake or play other sound.

Left out are settings that make it too slow, `SafeTextureCacheColorSamples = 0` and `AccurateCPUCache`, which `porpoise check` adds. `FPRF` and `AccurateNaNs` cost a tenth and change only results that a game does not read."""
from configparser import RawConfigParser

ACCURATE = {
    'Dolphin.ini': {
        'Core': {
            'DSPHLE': 'False',                  # the sound chip runs Porpoise's own program
        },
    },
    'GFX.ini': {
        'Settings': {
            'FastDepthCalc': 'False',
            'SafeTextureCacheColorSamples': '512',
        },
        'Hacks': {
            'BBoxEnable': 'True',
            'DeferEFBCopies': 'False',
            'EFBAccessEnable': 'True',
            'EFBEmulateFormatChanges': 'True',
            'EFBToTextureEnable': 'False',      # what is drawn into a texture also reaches memory
            'FastTextureSampling': 'False',
        },
    },
}


def make_accurate(config, chosen=()):
    """Changes the settings in this folder. Those in `chosen` stay as they are."""
    for name, sections in ACCURATE.items():
        settings = RawConfigParser(strict=False)
        settings.optionxform = str      # the names have capitals
        settings.read(config / name)
        for section, values in sections.items():
            if not settings.has_section(section):
                settings.add_section(section)
            for key, value in values.items():
                if key not in chosen:
                    settings.set(section, key, value)
        with (config / name).open('w') as file:
            settings.write(file)
