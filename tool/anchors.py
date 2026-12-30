"""The anchors of a Markdown page: the part after # in a link."""
import re


class Anchors:
    """The anchors of the headings of one page. A second heading with the same words gets a number."""

    def __init__(self):
        self.count = {}

    def add(self, heading):
        heading = re.sub(r'\]\([^)]*\)', ']', heading)      # for a link in a heading, only its text counts
        plain = re.sub(r'[^\w\- ]', '', heading.strip().lower()).replace(' ', '-')
        number = self.count.get(plain, 0)
        self.count[plain] = number + 1
        return f'{plain}-{number}' if number else plain


def anchors_of(text):
    """Returns every anchor of a page: those of its headings, and each `id`."""
    without_code = re.sub(r'^( *)(`{3,}).*?^\1\2$', '', text, flags=re.M | re.S)
    anchors = Anchors()
    return {anchors.add(heading) for heading in re.findall(r'^#{1,6} (.+)$', without_code, re.M)} | set(re.findall(r'\bid="([^"]+)"', without_code))
