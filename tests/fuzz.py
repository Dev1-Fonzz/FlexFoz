#!/usr/bin/env python3
"""Fuzz: ubah atur cara sedia ada secara rawak. Enjin mesti keluar dengan kod 0 atau 1, tidak terhempas atau tergantung."""
import pathlib, random, subprocess, sys, tempfile

binary = sys.argv[1]
rounds = int(sys.argv[2]) if len(sys.argv) > 2 else 1000
root = pathlib.Path(__file__).resolve().parent.parent
files = list((root / 'examples').rglob('*.flx')) + list((root / 'tests').rglob('*.flx'))
seeds = [p.read_text() for p in files]
rng = random.Random(1234)
ALPHABET = ' \n\t"\'#(){}[]:;,.+-*/%=<>!_0123456789abcxyzAB\u00e9'

def mutate(text):
    s = list(text) or ['x']
    for _ in range(rng.randint(1, 6)):
        if not s: s = ['x']
        op, i = rng.choice('dipsx'), rng.randrange(len(s))
        if op == 'd': del s[i]
        elif op == 'i': s.insert(i, rng.choice(ALPHABET))
        elif op == 'p': s[i:i] = list(rng.choice(seeds)[:rng.randint(1, 40)])
        elif op == 's':
            j = rng.randrange(len(s)); s[i], s[j] = s[j], s[i]
        else: s[i:i + rng.randint(1, 30)] = []
    return ''.join(s)

with tempfile.TemporaryDirectory() as d:
    case = pathlib.Path(d) / 'case.flx'
    for n in range(rounds):
        src = mutate(rng.choice(seeds))
        case.write_text(src)
        mode = 'run' if n % 10 == 0 else 'check'
        try:
            r = subprocess.run([binary, mode, str(case)], capture_output=True, timeout=30)
        except subprocess.TimeoutExpired:
            print('HANG', mode, repr(src)); sys.exit(1)
        if r.returncode not in (0, 1):
            print('CRASH', r.returncode, mode, repr(src)); print(r.stderr.decode(errors='replace')[:500]); sys.exit(1)
print('fuzz OK', rounds)
