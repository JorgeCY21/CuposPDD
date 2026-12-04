"""Integración de reservas, aislamiento, concurrencia y persistencia. Sin dependencias."""
import concurrent.futures
import csv
import io
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import urllib.error
import urllib.parse
import urllib.request

root = Path(__file__).resolve().parents[1]
binary = Path(os.environ.get('CUPOS_BINARY', str(root / 'cupos-web.exe'))).resolve()
with socket.socket() as sock:
    sock.bind(('127.0.0.1', 0))
    port = sock.getsockname()[1]
base = f'http://127.0.0.1:{port}'
temp = tempfile.TemporaryDirectory(prefix='cupos-integracion-')
storage = Path(temp.name) / 'cupos.tsv'
env = dict(os.environ, CUPOS_ADDR=f'127.0.0.1:{port}', CUPOS_DATA=str(storage))
process = None

def request(path, method='GET'):
    try:
        with urllib.request.urlopen(urllib.request.Request(base + path, method=method), timeout=5) as response:
            return response.status, response.read()
    except urllib.error.HTTPError as error:
        return error.code, error.read()

def state():
    status, body = request('/api/datos')
    assert status == 200
    return json.loads(body)

def start():
    global process
    process = subprocess.Popen([str(binary)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    for _ in range(60):
        if process.poll() is not None:
            raise RuntimeError('El servidor termino al iniciar')
        try:
            state()
            return
        except (OSError, urllib.error.URLError):
            time.sleep(0.05)
    raise RuntimeError('El servidor no inicio')

def stop():
    if process is not None and process.poll() is None:
        process.terminate()
        process.wait(timeout=5)

def operation(path, **params):
    status, body = request(path + '?' + urllib.parse.urlencode(params), 'POST')
    assert status == 200, (status, body)
    return json.loads(body)

def reserve(n, name='Ana Prueba', workshop=1):
    return operation('/api/reservas', taller=workshop, nombre=name, cantidad=n)

def cancel(rid):
    return operation('/api/cancelar', id=rid)

def occupied(tid=1):
    return next(t['ocupados'] for t in state()['talleres'] if t['id'] == tid)

try:
    start()
    for path in ['/', '/styles.css', '/app.js']:
        assert request(path)[0] == 200
    s = state()
    assert len(s['talleres']) == 3 and len(s['reservas']) == 13
    assert [t['ocupados'] for t in s['talleres']] == [28, 10, 20]
    print('PASS: tres talleres, trece reservas y recursos web servidos')
    for n in [0, 6, 4294967295, 3]:
        result = reserve(n)
        assert not result['aceptada'] and occupied() == 28
    print('PASS: cero, exceso por grupo, limite u32 y falta de aforo rechazados')
    for invalid in ['-1', '1.5', 'abc', '4294967296', '']:
        assert request('/api/reservas?' + urllib.parse.urlencode({'taller':1,'nombre':'Ana Prueba','cantidad':invalid}), 'POST')[0] == 400
    for query in ['taller=1&nombre=Ana&cantidad=1&cantidad=2', 'taller=1&nombre=%ZZ&cantidad=1', 'nombre=Ana&cantidad=1', 'taller=999&nombre=Ana&cantidad=1', 'taller=1&nombre=%3Cscript%3E&cantidad=1']:
        assert request('/api/reservas?' + query, 'POST')[0] == 400
    assert occupied() == 28
    print('PASS: entradas invalidas, duplicadas, mal codificadas y talleres inexistentes')
    before_other = [t for t in state()['talleres'] if t['id'] != 1]
    result = reserve(2, 'Ángela O\'Brien')
    assert result['aceptada'] and occupied() == 30
    rid = result['datos']['reservas'][0]['id']
    assert result['datos']['reservas'][0]['nombre'] == "Ángela O'Brien"
    assert [t for t in state()['talleres'] if t['id'] != 1] == before_other
    assert not reserve(1)['aceptada']
    assert cancel(rid)['aceptada'] and occupied() == 28
    assert not cancel(rid)['aceptada'] and occupied() == 28
    assert request('/api/cancelar?id=999999', 'POST')[0] == 400
    print('PASS: reserva con identidad, aislamiento entre talleres y doble cancelacion rechazada')
    assert reserve(1)['aceptada'] and occupied() == 29
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(lambda i: reserve(1, f'Persona {i}'), range(2)))
    assert sum(r['aceptada'] for r in results) == 1 and occupied() == 30
    print('PASS: dos reservas simultaneas del ultimo cupo; solo una aceptada')
    rid = next(r['id'] for r in state()['reservas'] if r['activa'] and r['taller'] == 1)
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(lambda _: cancel(rid), range(2)))
    assert sum(r['aceptada'] for r in results) == 1 and occupied() == 29
    print('PASS: dos cancelaciones simultaneas del mismo ID; solo una libera cupos')
    status, body = request('/api/exportar')
    rows = list(csv.reader(io.StringIO(body.decode('utf-8-sig'))))
    assert status == 200 and len(rows) == len(state()['reservas']) + 1
    assert any("Ángela O'Brien" in row for row in rows)
    print('PASS: CSV con todos los registros, estados y nombres Unicode')
    saved = state()
    stop()
    start()
    assert state() == saved
    print('PASS: reservas, estados y actividad conservados al reiniciar')
    before = state()
    original_bytes = storage.read_bytes()
    obstacle = storage.with_suffix('.tmp')
    obstacle.mkdir()
    status, _ = request('/api/reservas?' + urllib.parse.urlencode({'taller':2,'nombre':'Fallo Controlado','cantidad':1}), 'POST')
    assert status == 500 and state() == before and storage.read_bytes() == original_bytes
    obstacle.rmdir()
    print('PASS: fallo de guardado devuelve 500 sin confirmar cambios en memoria o archivo')
    stop()
    corrupt = 'CUPOS-PDD-V2\nR\t1\t999\t1\t1\t0\t416e61'
    storage.write_text(corrupt, encoding='utf-8')
    broken = subprocess.run([str(binary)], env=env, capture_output=True, timeout=5)
    assert broken.returncode != 0 and storage.read_text(encoding='utf-8') == corrupt
    print('PASS: almacenamiento incoherente impide iniciar y se conserva para revision')
    print('RESULTADO: todas las comprobaciones de integracion de la iteracion 2 pasaron.')
finally:
    stop()
    temp.cleanup()
