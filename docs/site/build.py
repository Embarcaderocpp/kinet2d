"""Rebuild the embedded offline chapters with Python 3 and Pandoc 3."""
import html
import re
import subprocess
from pathlib import Path

SITE = Path(__file__).resolve().parent
ROOT = SITE.parents[1]
repo = 'https://github.com/Embarcaderocpp/kinet2d/blob/dev/'
books = {key: (ROOT / path).read_text(encoding="utf-8")
         for key, path in [('guide', 'docs/guide.md'), ('readme', 'README.md')]}


def include(match):
    book, title = match.groups()
    if book == 'source':
        return '~~~rust\n' + (ROOT / title).read_text(encoding="utf-8") + '\n~~~'
    text = books[book]
    start = re.search(r'^(##+) ' + re.escape(title) + r'$', text, re.M)
    if not start:
        raise ValueError(title)
    section = re.split(r'^#{1,' + str(len(start[1])) + r'} ', text[start.end():],
                       maxsplit=1, flags=re.M)[0]
    return re.sub(r'\]\((?:\.\./)?(examples/|benches/)', '](' + repo + r'\1', section)


def compile_book(name):
    md = (SITE / (name + '.md')).read_text(encoding='utf-8')
    pages = re.split(r'^## (.+?) \| ([a-z]+) \| ([a-z]+) \| (.+)$', md, flags=re.M)[1:]
    for i in range(0, len(pages), 5):
        group, key, icon, title, body = pages[i:i+5]
        body = re.sub(r'\{\{(\w+):([^}]+)}}', include, body)
        result = subprocess.run(['pandoc', '-f', 'gfm', '-t', 'html5', '--no-highlight',
                                 '--wrap=none'], input=body, capture_output=True,
                                encoding='utf-8', check=True).stdout
        result = re.sub(r'<h([23]) id="[^"]+">', r'<h\1>', result)
        result = result.replace('<!--games-->', '<div class="cards"></div>')
        yield (f'<article hidden id="{key}" data-book="{name}" data-icon="{icon}" '
               f'data-group="{html.escape(group)}"><h1>{html.escape(title)}</h1>\n{result}</article>')


if __name__ == '__main__':
    chapters = list(compile_book("usage")) + list(compile_book("development"))
    (SITE / 'chapters.html').write_text('\n'.join(chapters) + '\n', encoding='utf-8')
