"""Draws small pictures and sounds with the standard library only, so every program here has art of its own. A game's art.py starts with `from art import *`, see games/*/art.py."""
from pictures import Canvas, png, rgb
from sounds import mix, notes, sound, tone

__all__ = ['Canvas', 'png', 'rgb', 'mix', 'notes', 'sound', 'tone']
