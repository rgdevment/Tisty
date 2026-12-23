// The plugin's side of Tisty's bridge: one port, calls both ways, values as JSON text.
var probe = (function () {
  // Tisty's colors become this page's own CSS variables, and its language the page's.
  var dress = function (look) {
    Object.keys(look.theme || {}).forEach(function (token) {
      document.documentElement.style.setProperty("--" + token, look.theme[token]);
    });
    document.documentElement.lang = look.language || "";
    document.documentElement.dataset.dark = look.dark ? "yes" : "no";
    document.documentElement.style.colorScheme = look.dark ? "dark" : "light";
  };
  var port = null;
  var shown = null;
  var asked = 0;
  var waiting = {};
  var answers = {};
  var ready = [];
  var send = function (message) {
    message.jsonrpc = "2.0";
    port.postMessage(JSON.stringify(message));
  };
  window.addEventListener("message", function (event) {
    if (port || !event.data || event.data.kind !== "hello" || !event.ports[0]) return;
    port = event.ports[0];
    shown = event.data.sheet || null;
    if (event.data.look) dress(event.data.look);
    port.onmessage = function (heard) {
      var data = JSON.parse(heard.data);
      if (!data.method && waiting[data.id]) {
        var pending = waiting[data.id];
        delete waiting[data.id];
        if ("result" in data) pending.done(data.result);
        else pending.refuse(data.error.message);
      } else if (data.method) {
        var answer = data.method === "look.changed" ? function (look) { dress(look); } : answers[data.method];
        var reply = function (ok, value) {
          var error = (value && value.refusal) || { code: -32603, message: "failed" };
          send(ok ? { id: data.id, result: value === undefined ? null : value } : { id: data.id, error: error });
        };
        if (!answer) return reply(false);
        Promise.resolve()
          .then(function () { return answer(data.params); })
          .then(function (value) { reply(true, value); }, function (why) { reply(false, why); });
      }
    };
    ready.forEach(function (one) { one(); });
  });
  return {
    call: function (method, args) {
      asked += 1;
      var id = asked;
      return new Promise(function (done, refuse) {
        waiting[id] = { done: done, refuse: refuse };
        send({ id: id, method: method, params: args || {} });
      });
    },
    sheet: function () { return shown; },
    answer: function (method, run) { answers[method] = run; },
    refuse: function (code, message) { return Promise.reject({ refusal: { code: code, message: message } }); },
    ready: function (then) { if (port) then(); else ready.push(then); },
  };
})();
