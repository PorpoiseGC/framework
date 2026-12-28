"""Lines that are not empty and not only a comment: count.py FOLDER…"""
import re, sys
from pathlib import Path
for where in sys.argv[1:]:
    p = Path(where); files = [p] if p.is_file() else [f for f in p.rglob('*') if f.suffix in ('.rs', '.c', '.h', '.py') and 'target' not in f.parts]; rows = {f.relative_to(p.parent): sum(1 for l in re.sub(r'/\*.*?\*/', lambda m: '\n' * m[0].count('\n'), f.read_text(), flags=re.S).splitlines() if l.strip() and not l.strip().startswith('//') and not (f.suffix == '.py' and l.strip().startswith('#'))) for f in files}
    print(f'{sum(rows.values()):6} {where}   ' + ', '.join(f'{f} {n}' for f, n in sorted(rows.items(), key=lambda r: -r[1])))
