# zylos F56.12: ponte do sandbox do Windows até o proxy de saída.
# O AppContainer não alcança o 127.0.0.1 de fora; esta ponte escuta no 127.0.0.1 de dentro
# (o que o Windows permite) e leva cada conexão por um cano nomeado que só este sandbox abre.
def _zylos_ponte():
    import os, socket, threading, _winapi

    cano = os.environ.pop("ZYLOS_PONTE_CANO", None)
    porta = os.environ.pop("ZYLOS_PONTE_PORTA", None)
    if not cano or not porta:
        return
    srv = socket.socket()
    srv.bind(("127.0.0.1", int(porta)))
    srv.listen(32)

    def abrir():
        for _ in range(50):
            try:
                return _winapi.CreateFile(
                    cano,
                    _winapi.GENERIC_READ | _winapi.GENERIC_WRITE,
                    0,
                    _winapi.NULL,
                    _winapi.OPEN_EXISTING,
                    _winapi.FILE_FLAG_OVERLAPPED,
                    _winapi.NULL,
                )
            except OSError as e:
                if getattr(e, "winerror", 0) != 231:  # ERROR_PIPE_BUSY
                    raise
                _winapi.WaitNamedPipe(cano, 2000)
        raise OSError("cano do zylos ocupado")

    def cano_para_socket(h, s, pendente):
        try:
            while True:
                ov, _ = _winapi.ReadFile(h, 65536, overlapped=True)
                pendente[0] = ov
                n, err = ov.GetOverlappedResult(True)
                pendente[0] = None
                if err or n == 0:
                    break
                s.sendall(ov.getbuffer())
        except OSError:
            pass
        try:
            s.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass

    def atender(s):
        try:
            h = abrir()
        except OSError:
            s.close()
            return
        pendente = [None]
        t = threading.Thread(target=cano_para_socket, args=(h, s, pendente), daemon=True)
        t.start()
        try:
            while True:
                d = s.recv(65536)
                if not d:
                    break
                while d:
                    ov, _ = _winapi.WriteFile(h, d, overlapped=True)
                    n, _ = ov.GetOverlappedResult(True)
                    d = d[n:]
        except OSError:
            pass
        t.join(5)
        ov = pendente[0]
        if ov is not None:
            try:
                ov.cancel()
            except OSError:
                pass
        _winapi.CloseHandle(h)
        s.close()

    def aceitar():
        while True:
            s, _ = srv.accept()
            threading.Thread(target=atender, args=(s,), daemon=True).start()

    threading.Thread(target=aceitar, daemon=True).start()


_zylos_ponte()
del _zylos_ponte
