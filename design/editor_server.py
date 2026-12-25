#!/usr/bin/env python3
"""Локальный сервер редактора макетов «Афиши»: отдаёт design/ и принимает автосохранение."""
import json
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

DESIGN_DIR = Path(__file__).resolve().parent
HOST = '127.0.0.1'
PORT = 8765


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(DESIGN_DIR), **kwargs)

    def send_cors(self):
        self.send_header('Access-Control-Allow-Origin', '*')
        self.send_header('Access-Control-Allow-Methods', 'GET, POST, OPTIONS')
        self.send_header('Access-Control-Allow-Headers', 'Content-Type')

    def end_headers(self):
        self.send_header('Cache-Control', 'no-store')
        super().end_headers()

    def do_OPTIONS(self):
        self.send_response(204)
        self.send_cors()
        self.end_headers()

    def do_GET(self):
        if self.path.split('?', 1)[0] == '/__ping':
            body = json.dumps({'ok': True}).encode('utf-8')
            self.send_response(200)
            self.send_header('Content-Type', 'application/json')
            self.send_header('Content-Length', str(len(body)))
            self.send_cors()
            self.end_headers()
            self.wfile.write(body)
            return
        super().do_GET()

    def do_POST(self):
        if self.path.split('?', 1)[0] != '/__save':
            self.send_error(404)
            return
        try:
            length = int(self.headers.get('Content-Length', '0'))
            if length <= 0 or length > 25 * 1024 * 1024:
                raise ValueError('bad size')
            data = json.loads(self.rfile.read(length).decode('utf-8'))
            rel = str(data.get('file', '')).lstrip('/')
            html = data.get('html')
            if not rel.endswith('.html') or not isinstance(html, str):
                raise ValueError('bad request')
            design_root = DESIGN_DIR.resolve()
            original = (DESIGN_DIR / rel).resolve()
            original.relative_to(design_root)
            if not original.exists():
                raise ValueError('unknown file')
            edited = original.with_name(original.stem + '-edited.html')
            edited.write_text(html, encoding='utf-8')
            log_rel = ''
            log_md = data.get('logMarkdown') or ''
            if log_md.strip():
                log_path = original.parent / 'edits-log.md'
                header = '# Журнал правок макетов «Афиша»\n'
                existing = log_path.read_text(encoding='utf-8') if log_path.exists() else header
                log_path.write_text(existing.rstrip() + '\n' + log_md.lstrip('\n') + '\n', encoding='utf-8')
                log_rel = str(log_path.relative_to(DESIGN_DIR))
            body = json.dumps({
                'ok': True,
                'html': str(edited.relative_to(DESIGN_DIR)),
                'log': log_rel,
            }).encode('utf-8')
            self.send_response(200)
            self.send_header('Content-Type', 'application/json')
            self.send_header('Content-Length', str(len(body)))
            self.send_cors()
            self.end_headers()
            self.wfile.write(body)
        except Exception as exc:
            body = json.dumps({'ok': False, 'error': str(exc)}).encode('utf-8')
            self.send_response(400)
            self.send_header('Content-Type', 'application/json')
            self.send_header('Content-Length', str(len(body)))
            self.send_cors()
            self.end_headers()
            self.wfile.write(body)


if __name__ == '__main__':
    print(f'Editor server: http://{HOST}:{PORT}/design-kit.html')
    print('Откройте макет через этот адрес или файл при запущенном сервере.')
    ThreadingHTTPServer((HOST, PORT), Handler).serve_forever()
