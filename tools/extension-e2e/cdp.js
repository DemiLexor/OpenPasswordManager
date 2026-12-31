// Minimal CDP client over WebSocket (Node 22+ global WebSocket).
exports.connect = (url) => new Promise((resolve, reject) => {
  const ws = new WebSocket(url);
  let id = 0; const pending = new Map(); const listeners = [];
  ws.onmessage = (e) => {
    const m = JSON.parse(e.data);
    if (m.id && pending.has(m.id)) { const p = pending.get(m.id); pending.delete(m.id); m.error ? p.rej(new Error(JSON.stringify(m.error))) : p.res(m.result); }
    else listeners.forEach((l) => l(m));
  };
  ws.onerror = reject;
  ws.onopen = () => resolve({
    send: (method, params = {}, sessionId) => new Promise((res, rej) => { const i = ++id; pending.set(i, { res, rej }); ws.send(JSON.stringify({ id: i, method, params, sessionId })); }),
    on: (f) => listeners.push(f),
    close: () => ws.close(),
  });
});
exports.evalIn = async (c, expr, sessionId) => {
  const r = await c.send('Runtime.evaluate', { expression: expr, awaitPromise: true, returnByValue: true }, sessionId);
  if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description || r.exceptionDetails.text);
  return r.result.value;
};
exports.sleep = (ms) => new Promise((r) => setTimeout(r, ms));
exports.appPage = async () => {
  const list = await (await fetch('http://127.0.0.1:9333/json')).json();
  return exports.connect(list.find((t) => t.type === 'page').webSocketDebuggerUrl);
};
