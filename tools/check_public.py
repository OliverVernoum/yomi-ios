"""Stops anything but our own test app reaching GitHub: check_public.py [IPA]"""
import re, struct, subprocess, sys, zipfile

OURS = {'icon.png', 'icon.png.import', 'main.gd', 'main.tscn', 'check.gd', 'fight/lib.tres', 'fight/FGObject.gdns',
        'fight/FixedMath.gdns', 'fight/NativeMethods.gdns'}  # everything in app/ that may be packed
ALLOWED = re.compile(r'(\.gitignore|README\.md|\.github/workflows/[\w-]+\.yml|tools/[\w-]+\.py|fight/(Cargo\.(toml|lock)|src/\w+\.rs)'
                     r'|app/(project\.godot|export_presets\.cfg|%s))$' % '|'.join(map(re.escape, sorted(OURS))))
PACKED = re.compile(r'res://(project\.binary|(main|check)\.gdc|(main|check)\.gd\.remap|\.import/icon\.png-[0-9a-f]{32}\.stex|%s)$'
                    % '|'.join(map(re.escape, sorted(OURS))))

def packed(data):
    """Names in a Godot 3 .pck."""
    assert data[:4] == b'GDPC', 'not a .pck'
    count, = struct.unpack_from('<I', data, 84)
    at, names = 88, []
    for _ in range(count):
        size, = struct.unpack_from('<I', data, at)
        names.append(data[at + 4:at + 4 + size].rstrip(b'\0').decode())
        at += 4 + size + 32
    return names

def strangers(names, rule):
    return [n for n in names if not rule.match(n)]

assert strangers(['app/main.gd', 'app/tbfg.dll', 'tools/x.py', 'fight/src/lib.rs', 'app/Global.gd'], ALLOWED) == ['app/tbfg.dll', 'app/Global.gd']
assert strangers(['res://main.gdc', 'res://characters/BaseChar.gdc'], PACKED) == ['res://characters/BaseChar.gdc']

files = set(subprocess.check_output(['git', 'log', 'HEAD', '--format=', '--name-only', '-z'], text=True).replace('\n', '').split('\0')) - {''}
assert files, 'no history to check'
bad = strangers(files, ALLOWED)
if len(sys.argv) > 1:
    app = zipfile.ZipFile(sys.argv[1])
    packs = [n for n in app.namelist() if n.endswith('.pck')]
    assert len(packs) == 1, packs
    bad += strangers(packed(app.read(packs[0])), PACKED)
    bad += [n for n in app.namelist() if n.lower().endswith(('.dll', '.so', '.dylib', '.zip', '.gdc'))]
if bad:
    sys.exit('NOT OURS: ' + ', '.join(sorted(bad)))
print('Public check: only our own files')
