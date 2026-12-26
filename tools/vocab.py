#!/usr/bin/env python3
"""Perpustakaan kosa kata FlexFoz: sumber tunggal untuk dokumen, llms.txt dan warna sintaks.
  python3 tools/vocab.py generate   tulis semula fail terjana
  python3 tools/vocab.py check      semak serasi dengan enjin dan fail terjana tidak lapuk
"""
import json, re, sys, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
V = lambda n: json.loads((ROOT / 'vocabulary' / f'{n}.json').read_text())
MARK = ('# --- generated: python3 tools/vocab.py generate ---', '# --- end generated ---')

def md():
    k, t, o, s, el, st, pl = (V(n) for n in ('keywords', 'types', 'operators', 'symbols', 'elements', 'style', 'planned'))
    out = ['# FlexFoz vocabulary', '', 'Generated from `vocabulary/*.json`. Edit those files, then run `python3 tools/vocab.py generate`.', '']
    def table(title, rows, cols):
        out.extend([f'## {title}', '', '| ' + ' | '.join(c[0] for c in cols) + ' |', '|' + '---|' * len(cols)])
        for r in rows: out.append('| ' + ' | '.join(str(c[1](r)).replace('|', '\\|').replace('\n', ' ') for c in cols) + ' |')
        out.append('')
    table('Keywords', k, [('Word', lambda r: f"`{r['name']}`"), ('Meaning', lambda r: r['desc']), ('Malay', lambda r: r['ms']), ('Syntax', lambda r: f"`{r['syntax']}`"), ('Since', lambda r: r['since'])])
    table('Types', t, [('Type', lambda r: f"`{r['name']}`"), ('Meaning', lambda r: r['desc']), ('Malay', lambda r: r['ms'])])
    table('Built-in functions', V('builtins'), [('Function', lambda r: f"`{r['signature']}`"), ('Meaning', lambda r: r['desc']), ('Malay', lambda r: r['ms'])])
    table('Operators', o, [('Operator', lambda r: f"`{r['name']}`"), ('Meaning', lambda r: r['desc']), ('Precedence', lambda r: r['precedence'])])
    table('Symbols', s, [('Symbol', lambda r: f"`{r['name']}`"), ('Meaning', lambda r: r['desc'])])
    table('Elements', el, [('Element', lambda r: f"`{r['name']}`"), ('Kind', lambda r: r['kind']), ('Meaning', lambda r: r['desc'])])
    table('Style properties', st, [('Property', lambda r: f"`{r['name']}`"), ('CSS', lambda r: f"`{r['css']}`"), ('Value', lambda r: r['value']), ('Meaning', lambda r: r['desc'])])
    table('Planned (not supported yet)', pl, [('Word', lambda r: f"`{r['name']}`"), ('Purpose', lambda r: r['desc'])])
    return '\n'.join(out)

def llms_block():
    names = lambda n: ' '.join(x['name'] for x in V(n))
    return '\n'.join([MARK[0], 'Keywords: ' + names('keywords'), 'Types: ' + names('types'), 'Built-in functions: ' + names('builtins'), 'Operators: ' + names('operators'),
        'Elements: ' + names('elements'), 'Style properties: ' + names('style'), 'Planned, NOT supported yet: ' + names('planned'), MARK[1]])

def grammar():
    k = V('keywords'); words = lambda xs: '|'.join(x['name'] for x in xs)
    control = [x for x in k if x['name'] not in ('true', 'false', 'print')]
    return json.dumps({'scopeName': 'source.flx', 'patterns': [
        {'name': 'comment.line.flx', 'match': '#.*$'},
        {'name': 'string.quoted.double.flx', 'match': '"(\\\\.|[^"\\\\])*"'},
        {'name': 'string.quoted.single.flx', 'match': "'(\\\\.|[^'\\\\])*'"},
        {'name': 'keyword.control.flx', 'match': f'\\b({words(control)})\\b'},
        {'name': 'storage.type.flx', 'match': f"\\b({words(V('types'))})\\b"},
        {'name': 'constant.language.flx', 'match': '\\b(true|false)\\b'},
        {'name': 'support.function.flx', 'match': '\\b(print|' + '|'.join(x['name'] for x in V('builtins')) + ')\\b'},
        {'name': 'constant.numeric.flx', 'match': '\\b\\d+(\\.\\d+)?\\b'}]}, indent=2) + '\n'

def outputs():
    llms = (ROOT / 'llms.txt').read_text()
    head = llms.split(MARK[0])[0].rstrip('\n')
    return {'docs/VOCABULARY.md': md() + '\n', 'llms.txt': head + '\n\n' + llms_block() + '\n', 'vscode/syntaxes/flx.json': grammar(),
            'web/vocab.js': 'const VOCAB = ' + json.dumps(sorted({x['name'] for n in ('keywords', 'types', 'builtins', 'elements') for x in V(n)})) + ';\n'}

def engine_lists():
    c = (ROOT / 'src/compiler.rs').read_text(); l = (ROOT / 'src/layout.rs').read_text()
    strs = lambda s: re.findall(r'"([^"]+)"', s)
    reserved = set(strs(re.search(r'const RESERVED[^=]*=\s*&?\[(.*?)\];', c, re.S).group(1)))
    tags = set(strs(re.search(r'pub const TAGS[^=]*=\s*&\[(.*?)\];', c, re.S).group(1)))
    empty = set(strs(re.search(r'const EMPTY_TAGS[^=]*=\s*&\[(.*?)\];', c, re.S).group(1)))
    props2 = set(strs(re.search(r'const PROPS[^=]*=\s*&\[(.*?)\];', l, re.S).group(1)))
    arms = re.search(r'match \*key \{(.*?)_ =>', l, re.S).group(1)
    props = {m for line in arms.splitlines() for m in re.findall(r'"([a-z]+)"', line.split('=>')[0])}
    return reserved, tags, empty, props, props2

def check():
    problems = []
    reserved, tags, empty, props, props2 = engine_lists()
    want = {x['name'] for x in V('keywords') + V('types') + V('builtins') if x.get('reserved')}
    for label, have, expect in (('reserved words', reserved, want), ('elements', tags, {x['name'] for x in V('elements')}),
                                ('empty elements', empty, {x['name'] for x in V('elements') if x['kind'] == 'void'}),
                                ('style properties', props, {x['name'] for x in V('style')})):
        if have != expect: problems.append(f'{label}: engine-only {sorted(have - expect)}, vocabulary-only {sorted(expect - have)}')
    if props != props2: problems.append(f'PROPS list and match arms differ: {sorted(props ^ props2)}')
    supported = {x['name'] for n in ('keywords', 'types', 'elements', 'builtins') for x in V(n)}
    clash = supported & {x['name'] for x in V('planned')}
    if clash: problems.append(f'planned words already supported: {sorted(clash)}')
    for path, text in outputs().items():
        if (ROOT / path).read_text() != text: problems.append(f'{path} is stale: run python3 tools/vocab.py generate')
    return problems

if __name__ == '__main__':
    cmd = sys.argv[1] if len(sys.argv) > 1 else ''
    if cmd == 'generate':
        for path, text in outputs().items(): (ROOT / path).write_text(text)
        print('generated')
    elif cmd == 'check':
        p = check(); print('\n'.join(p) if p else 'vocabulary OK'); sys.exit(1 if p else 0)
    else: sys.exit(__doc__)
