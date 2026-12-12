// zylos F56.12: ponte do sandbox do Windows até o proxy de saída (veja sitecustomize.py).
'use strict';
(() => {
  const cano = process.env.ZYLOS_PONTE_CANO;
  const porta = process.env.ZYLOS_PONTE_PORTA;
  delete process.env.ZYLOS_PONTE_CANO;
  delete process.env.ZYLOS_PONTE_PORTA;
  if (!cano || !porta) return;
  const net = require('net');
  const srv = net.createServer((s) => {
    const c = net.connect(cano);
    // A conexão do próprio bot já segura o processo enquanto espera a resposta.
    s.unref();
    c.unref();
    s.pipe(c);
    c.pipe(s);
    const fim = () => { s.destroy(); c.destroy(); };
    s.on('error', fim);
    c.on('error', fim);
    s.on('close', fim);
    c.on('close', fim);
  });
  // Porta tomada (corrida rara): o bot fica sem rede, mas não cai.
  srv.on('error', (e) => { process.stderr.write(`zylos: ponte da rede falhou: ${e.message}\n`); });
  srv.listen(Number(porta), '127.0.0.1');
  // Não segura o processo vivo depois que o código do bot termina.
  srv.unref();
})();
