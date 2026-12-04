"""Verifica el original y exige rechazo formal de seis defectos controlados."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument('--verus', required=True)
args = parser.parse_args()
verus = Path(args.verus).resolve()
root = Path(__file__).resolve().parents[1]
source = (root / 'src' / 'cupos.rs').read_text(encoding='utf-8')
env = dict(os.environ)
env['PATH'] = str(Path.home() / '.cargo' / 'bin') + os.pathsep + env.get('PATH', '')
mutations = [
    ('rechazar_reserva_valida', 'if cantidad > 0 && cantidad <= capacidad - ocupados {', 'if false {'),
    ('aceptar_exceso_sin_actualizar', '(false, ocupados)', '(true, ocupados)'),
    ('reserva_sin_incremento', '(true, ocupados + cantidad)', '(true, ocupados)'),
    ('cancelacion_sin_decremento', '(true, ocupados - cantidad)', '(true, ocupados)'),
    ('omitir_limite_por_grupo', 'if cantidad <= 5 { reservar', 'if true { reservar'),
    ('cancelar_registro_inactivo', 'if activa {', 'if true {'),
]

def run(path):
    return subprocess.run([str(verus), str(path)], capture_output=True, text=True, env=env, timeout=120)

original = run(root / 'src' / 'cupos.rs')
assert original.returncode == 0 and '4 verified, 0 errors' in original.stdout, original.stdout + original.stderr
print('PASS: original - 4 verified, 0 errors')
with tempfile.TemporaryDirectory(prefix='cupos-pdd-mutaciones-') as directory:
    for name, before, after in mutations:
        assert before in source
        path = Path(directory) / (name + '.rs')
        path.write_text(source.replace(before, after, 1), encoding='utf-8')
        result = run(path)
        output = result.stdout + result.stderr
        assert result.returncode != 0 and 'postcondition not satisfied' in output, output
        print(f'PASS: {name} - Verus rechazo el defecto por incumplir una postcondicion')
print('RESULTADO: 6 de 6 mutaciones rechazadas. Los originales no se modificaron.')
