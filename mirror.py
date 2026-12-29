"""A local copy of a few files of dl.playhorizon.dev for throwaway test computers: Horizon's own signed list and the files it names,
unchanged. The launcher still checks the signature and every checksum itself. Everything else is passed on from the real site.
  mirror.py FOLDER CERT KEY REAL_ADDRESS PORT"""
import http.server, os, pathlib, ssl, subprocess, sys
root, cert, key, real, port = pathlib.Path(sys.argv[1]), *sys.argv[2:6]
class H(http.server.BaseHTTPRequestHandler):
    protocol_version = 'HTTP/1.1'
    def do_GET(self):
        path = self.path.split('?')[0].lstrip('/')
        here = root / path
        if '..' not in path and here.is_file(): code, body = 200, here.read_bytes()
        else:
            cmd = ['curl', '-sS', '-w', '\n%{http_code}', f'https://dl.playhorizon.dev/{path}']
            if real != 'proxy': cmd[1:1] = ['--resolve', f'dl.playhorizon.dev:443:{real}']
            env = {k: v for k, v in os.environ.items() if k not in ('SSL_CERT_FILE', 'NO_PROXY', 'no_proxy')}
            out = subprocess.run(cmd, capture_output=True, env=env).stdout
            body, _, code = out.rpartition(b'\n'); code = int(code or 502) or 502
        print(code, len(body), path, 'saved' if here.is_file() else 'passed on', flush=True)
        self.send_response(code); self.send_header('Content-Length', str(len(body))); self.end_headers(); self.wfile.write(body)
    def log_message(self, *a): pass
s = http.server.ThreadingHTTPServer(('127.0.0.1', int(port)), H)
c = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); c.load_cert_chain(cert, key); s.socket = c.wrap_socket(s.socket, server_side=True)
s.serve_forever()
