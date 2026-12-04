"""Pruebas HTTP sobre una instancia nueva del binario compilado. Solo biblioteca estandar."""
import concurrent.futures
import json
import os
from pathlib import Path
import socket
import subprocess
import time
import urllib.error
import urllib.request

root = Path(__file__).resolve().parents[1]
with socket.socket() as sock:
    sock.bind(('127.0.0.1', 0))
    port = sock.getsockname()[1]
base = f'http://127.0.0.1:{port}'
env = dict(os.environ, CUPOS_ADDR=f'127.0.0.1:{port}')
process = subprocess.Popen([str(root / 'cupos-web.exe')], env=env, stdout=subprocess.DEVNULL)

def request(path, method='GET'):
    req = urllib.request.Request(base + path, method=method)
    try:
        with urllib.request.urlopen(req, timeout=5) as response:
            return response.status, response.read()
    except urllib.error.HTTPError as error:
        return error.code, error.read()

def state():
    status, body = request('/api/estado')
    assert status == 200
    return json.loads(body)

def operation(action, quantity):
    status, body = request(f'/api/{action}?cantidad={quantity}', 'POST')
    assert status == 200
    return json.loads(body)

try:
    for attempt in range(50):
        try:
            state()
            break
        except (OSError, urllib.error.URLError):
            time.sleep(0.1)
    else:
        raise RuntimeError('El servidor no inicio')
    status, html = request('/')
    assert status == 200 and b'Gestionar cupos' in html
    print('PASS: pagina servida por HTTP')
    assert state() == {'capacidad': 30, 'ocupados': 28, 'disponibles': 2}
    assert operation('reservar', 2)['ocupados'] == 30
    r = operation('reservar', 1)
    assert not r['aceptada'] and r['antes'] == r['ocupados'] == 30
    assert operation('cancelar', 3)['ocupados'] == 27
    r = operation('cancelar', 28)
    assert not r['aceptada'] and r['ocupados'] == 27
    print('PASS: reservas y cancelaciones en limites validos e invalidos')
    for action in ['reservar', 'cancelar']:
        r = operation(action, 0)
        assert not r['aceptada'] and r['ocupados'] == 27
    print('PASS: cantidades cero rechazadas sin cambiar estado')
    for value in ['-1', '1.5', 'abc', '4294967296', '', '1&cantidad=2']:
        for action in ['reservar', 'cancelar']:
            status, _ = request(f'/api/{action}?cantidad={value}', 'POST')
            assert status == 400, (value, status)
            assert state()['ocupados'] == 27
    print('PASS: negativos, decimales, texto, fuera de rango y parametros ambiguos rechazados')
    assert operation('cancelar', 27)['ocupados'] == 0
    assert operation('reservar', 29)['ocupados'] == 29
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        results = list(pool.map(lambda _: operation('reservar', 1), range(2)))
    assert sum(r['aceptada'] for r in results) == 1
    assert state()['ocupados'] == 30
    print('PASS: dos reservas concurrentes del ultimo cupo; solo una aceptada')
    print('RESULTADO: todas las comprobaciones HTTP pasaron. La interfaz visual requiere revision en navegador.')
finally:
    process.terminate()
    process.wait(timeout=5)
