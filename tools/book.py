#!/usr/bin/env python3
"""Buku FlexFoz: sahkan semua contoh dan hasilkan book/ALL.md serta book/index.json.
  python3 tools/book.py build            tulis fail terjana
  python3 tools/book.py build --check    gagal jika fail terjana lapuk
  python3 tools/book.py test BINARI      jalankan setiap blok kod dengan enjin
Blok ```flx disemak. ```flx diikuti ```output dijalankan dan dibandingkan.
```flx fail diikuti ```error mesti gagal dengan teks itu."""
import json, pathlib, re, subprocess, sys, tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
BOOK = ROOT / 'book'
CHAPTERS = sorted(BOOK.glob('[0-9][0-9]-*.md'))
FENCE = re.compile(r'^```(\S*)(?: (\S+))?\n(.*?)^```$', re.M | re.S)

def generated():
    parts, index = [], []
    for p in CHAPTERS:
        text = p.read_text()
        title = re.search(r'^# (.+)$', text, re.M).group(1)
        summary = re.search(r'^> Summary: (.+)$', text, re.M).group(1)
        keywords = [k.strip() for k in re.search(r'^> Keywords: (.+)$', text, re.M).group(1).split(',')]
        index.append({'id': p.stem, 'file': f'book/{p.name}', 'title': title, 'summary': summary, 'keywords': keywords, 'words': len(text.split())})
        parts.append(text.strip())
    head = '# The FlexFoz Book\n\nOne text for AI assistants and people. Chapters build on each other; chapter 0 holds the laws. Every example was run by the test suite.\n'
    return {'book/ALL.md': head + '\n\n---\n\n' + '\n\n---\n\n'.join(parts) + '\n',
            'book/index.json': json.dumps(index, indent=2) + '\n'}

def run(binary, mode, path):
    return subprocess.run([binary, mode, str(path)], capture_output=True, text=True, timeout=60)

def test(binary):
    bad = total = 0
    with tempfile.TemporaryDirectory() as d:
        case = pathlib.Path(d) / 'case.flx'
        for chapter in CHAPTERS:
            text = chapter.read_text()
            blocks = [(m.group(1), m.group(2), m.group(3), text[:m.start()].count('\n') + 2) for m in FENCE.finditer(text)]
            for i, (lang, flag, body, line) in enumerate(blocks):
                if lang != 'flx': continue
                nxt = blocks[i + 1] if i + 1 < len(blocks) else None
                case.write_text(body)
                if flag == 'fail':
                    r = run(binary, 'run', case)
                    want = nxt[2].strip() if nxt and nxt[0] == 'error' else ''
                    ok = r.returncode == 1 and want in (r.stdout + r.stderr)
                    detail = f'expected failure containing {want!r}'
                elif nxt and nxt[0] == 'output':
                    r = run(binary, 'run', case)
                    ok = r.returncode == 0 and r.stdout.rstrip('\n') == nxt[2].rstrip('\n')
                    detail = f'expected output {nxt[2].rstrip()!r}'
                else:
                    r = run(binary, 'check', case)
                    ok = r.returncode == 0
                    detail = 'expected a clean check'
                total += 1
                if not ok:
                    bad += 1
                    print(f'FAIL {chapter.name}:{line}: {detail}\n  got rc={r.returncode} stdout={r.stdout[:300]!r} stderr={r.stderr[:300]!r}')
    print(f'book: {total} examples, {bad} failed')
    return 1 if bad else 0

if __name__ == '__main__':
    cmd = sys.argv[1] if len(sys.argv) > 1 else ''
    if cmd == 'build':
        out = generated()
        if '--check' in sys.argv:
            stale = [k for k, v in out.items() if not (ROOT / k).exists() or (ROOT / k).read_text() != v]
            print('book files stale: ' + ', '.join(stale) if stale else 'book OK'); sys.exit(1 if stale else 0)
        for k, v in out.items(): (ROOT / k).write_text(v)
        print('generated')
    elif cmd == 'test' and len(sys.argv) > 2:
        sys.exit(test(sys.argv[2]))
    else:
        sys.exit(__doc__)
