"use strict";
// The replay of a simulated run over the graph, from the replay file embedded in the page
// (`agenticspec-sim-replay/1`). Every number it shows is read from that file at the time on the
// scrubber: a part's last change of queue length, busy count and spend at or before it, and a link
// that a crossing of the run spans at that time. Playing moves the time forward; nothing else does.
//
// A page served by `sim run --live` embeds a file with no runs and a `live` key instead: the page
// reads the run's streams from the server (server-sent events, one channel per stream), each event
// with the replay records of its moment, and adds each stream as a run once its first event is in.
// The scrubber then ends at the time of the last event received; the page follows that time until
// it is scrubbed or played, and it shows the newest stream until another run is chosen.
(function () {
  var box = document.getElementById("replay");
  var source = document.getElementById("agenticspec-replay");
  if (!box || !source) return;
  var doc = JSON.parse(source.textContent);
  var live = doc.live || null;
  var runs = doc.runs || [];
  var horizon = Number(doc.horizon_seconds) || 0;
  var end = horizon;
  var pick = box.querySelector("[data-replay-run]");
  var speedPick = box.querySelector("[data-replay-speed]");
  var scrub = box.querySelector("[data-replay-time]");
  var clock = box.querySelector("[data-replay-clock]");
  var body = box.querySelector("[data-replay-parts]");
  var playButton = box.querySelector("[data-replay='play']");
  var pauseButton = box.querySelector("[data-replay='pause']");

  function two(n) { return n < 10 ? "0" + n : String(n); }
  function hms(t) {
    var s = Math.floor(t);
    return Math.floor(s / 3600) + ":" + two(Math.floor(s / 60) % 60) + ":" + two(s % 60);
  }
  function usd(x) { return "$" + x.toFixed(x >= 100 ? 0 : 2); }
  function label(r) {
    if (r.stream) return r.label + " · live";
    var text = r.label + " · seed " + (r.seed_index + 1);
    return r.events ? text + " · events.jsonl" : text;
  }
  // The number of entries of the sorted `a` at or before `t`.
  function upto(a, t) {
    var lo = 0, hi = a.length;
    while (lo < hi) {
      var mid = (lo + hi) >> 1;
      if (a[mid] <= t) lo = mid + 1; else hi = mid;
    }
    return lo;
  }
  // Puts `x` into the sorted `a`, after every entry equal to it.
  function insert(a, x) { a.splice(upto(a, x), 0, x); }
  function times(series) { return series.map(function (p) { return p[0]; }); }
  function byNumber(a, b) { return a - b; }

  function option(r, i) {
    var o = document.createElement("option");
    o.value = String(i);
    o.textContent = label(r);
    pick.appendChild(o);
  }
  runs.forEach(option);

  var parts = [];
  var byName = {};
  var links = {};
  var current = null;
  var t = 0;
  var playing = false;
  var last = 0;

  function row(p) {
    var tr = document.createElement("tr");
    tr.setAttribute("data-replay-part", p.name);
    var th = document.createElement("th");
    th.scope = "row";
    th.textContent = p.name;
    tr.appendChild(th);
    for (var i = 0; i < 3; i++) tr.appendChild(document.createElement("td"));
    p.row = tr;
    return tr;
  }

  // The part `name` of the run shown, its row put in the table in the order of the names.
  function partOf(name) {
    var p = byName[name];
    if (p) return p;
    p = byName[name] = { name: name, counts: [], ct: [], spend: [], st: [], row: null };
    var at = 0;
    while (at < parts.length && parts[at].name < name) at++;
    body.insertBefore(row(p), at < parts.length ? parts[at].row : null);
    parts.splice(at, 0, p);
    return p;
  }

  function linkOf(c) {
    var key = c[0] + "\u0000" + c[1];
    return links[key] || (links[key] = { starts: [], ends: [] });
  }

  function prepare(r) {
    current = r;
    parts = Object.keys(r.parts).sort().map(function (name) {
      var s = r.parts[name];
      return { name: name, counts: s.counts.slice(), ct: times(s.counts), spend: s.spend.slice(), st: times(s.spend), row: null };
    });
    byName = {};
    parts.forEach(function (p) { byName[p.name] = p; });
    links = {};
    r.crossings.forEach(function (c) {
      var l = linkOf(c);
      l.starts.push(c[2]);
      l.ends.push(c[3]);
    });
    Object.keys(links).forEach(function (k) {
      links[k].starts.sort(byNumber);
      links[k].ends.sort(byNumber);
    });
    body.textContent = "";
    parts.forEach(function (p) { body.appendChild(row(p)); });
  }

  function show() {
    box.setAttribute("data-t", String(t));
    if (live) box.setAttribute("data-received", String(current ? current.received : 0));
    scrub.max = String(end);
    scrub.value = String(t);
    clock.textContent = hms(t) + " of " + hms(horizon);
    var graph = document.querySelector("svg.graph");
    parts.forEach(function (p) {
      var i = upto(p.ct, t) - 1;
      var j = upto(p.st, t) - 1;
      var q = i >= 0 ? p.counts[i][1] : 0;
      var b = i >= 0 ? p.counts[i][2] : 0;
      var s = j >= 0 ? p.spend[j][1] : 0;
      var cells = p.row.children;
      p.row.setAttribute("data-queue", String(q));
      p.row.setAttribute("data-busy", String(b));
      p.row.setAttribute("data-spend", String(s));
      cells[1].textContent = String(q);
      cells[2].textContent = String(b);
      cells[3].textContent = usd(s);
      var node = graph && graph.querySelector('.node[data-part="' + CSS.escape(p.name) + '"]');
      if (node) {
        node.setAttribute("data-queue", String(q));
        node.setAttribute("data-busy", String(b));
        node.setAttribute("data-spend", String(s));
      }
    });
    if (graph) {
      graph.querySelectorAll(".edge[data-from][data-to]").forEach(function (e) {
        var l = links[e.getAttribute("data-from") + "\u0000" + e.getAttribute("data-to")];
        var n = l ? upto(l.starts, t) - upto(l.ends, t) : 0;
        if (n > 0) e.setAttribute("data-carrying", String(n));
        else e.removeAttribute("data-carrying");
      });
    }
  }

  function state(s) {
    box.setAttribute("data-state", s);
    playButton.setAttribute("aria-pressed", String(s === "playing"));
    pauseButton.setAttribute("aria-pressed", String(s === "paused"));
  }

  function frame(now) {
    if (!playing) return;
    var dt = Math.max(0, now - last) / 1000;
    last = now;
    t = Math.min(end, t + dt * Number(speedPick.value));
    show();
    if (t >= end) {
      playing = false;
      state("ended");
      return;
    }
    requestAnimationFrame(frame);
  }

  // Whether the time shown follows the last event received (live only).
  var follow = true;
  var picked = false;

  playButton.addEventListener("click", function () {
    if (playing) return;
    if (t >= end) t = 0;
    follow = false;
    playing = true;
    last = performance.now();
    state("playing");
    requestAnimationFrame(frame);
  });
  pauseButton.addEventListener("click", function () {
    if (!playing) return;
    playing = false;
    state("paused");
  });
  scrub.addEventListener("input", function () {
    t = Math.min(end, Math.max(0, Number(scrub.value)));
    follow = live !== null && t >= end;
    show();
  });
  pick.addEventListener("change", function () {
    picked = true;
    choose(runs[Number(pick.value)]);
  });

  function choose(r) {
    prepare(r);
    if (live) {
      end = r.last;
      if (follow || t > end) t = end;
    }
    show();
  }

  if (!live) {
    scrub.max = String(end);
    var first = 0;
    runs.forEach(function (r, i) { if (r.events) first = i; });
    pick.value = String(first);
    if (runs.length) prepare(runs[first]);
    show();
    state("ready");
    return;
  }

  // Live: one run per stream, added with its first event.
  end = 0;
  var drawing = false;
  function redraw() {
    if (drawing) return;
    drawing = true;
    requestAnimationFrame(function () {
      drawing = false;
      show();
    });
  }

  // Adds the replay records of one moment to the run `r`, and to what the page shows of it.
  function add(r, records) {
    var shownNow = r === current;
    Object.keys(records.parts || {}).forEach(function (name) {
      var s = records.parts[name];
      var into = r.parts[name] || (r.parts[name] = { counts: [], spend: [] });
      var p = shownNow ? partOf(name) : null;
      s.counts.forEach(function (c) {
        into.counts.push(c);
        if (p) { p.counts.push(c); p.ct.push(c[0]); }
      });
      s.spend.forEach(function (x) {
        into.spend.push(x);
        if (p) { p.spend.push(x); p.st.push(x[0]); }
      });
    });
    (records.crossings || []).forEach(function (c) {
      r.crossings.push(c);
      if (shownNow) {
        var l = linkOf(c);
        insert(l.starts, c[2]);
        insert(l.ends, c[3]);
      }
    });
  }

  function received(r, t1) {
    r.received += 1;
    r.last = Math.max(r.last, t1);
    if (!picked && current !== r) {
      pick.value = String(r.index);
      prepare(r);
      follow = true;
    }
    if (r === current) {
      end = r.last;
      if (follow && !playing) t = end;
    }
  }

  var open = live.streams.length;
  box.setAttribute("data-live", "streaming");
  live.streams.forEach(function (name) {
    var r = null;
    var es = new EventSource(live.feed + encodeURIComponent(name));
    function run() {
      if (r) return r;
      r = { stream: name, label: name, parts: {}, crossings: [], received: 0, last: 0, index: runs.length };
      runs.push(r);
      option(r, r.index);
      return r;
    }
    es.addEventListener("end", function (m) {
      es.close();
      var tail = JSON.parse(m.data);
      add(run(), tail.records || {});
      r.ended = true;
      open -= 1;
      if (open === 0) box.setAttribute("data-live", "ended");
      redraw();
    });
    // Every other event of the stream: its line, then the records of its moment.
    function message(m) {
      var at = m.data.indexOf("\n");
      var line = JSON.parse(at < 0 ? m.data : m.data.slice(0, at));
      var records = at < 0 ? {} : JSON.parse(m.data.slice(at + 1));
      var x = run();
      add(x, records);
      received(x, Number(line.t_seconds) || 0);
      redraw();
    }
    es.addEventListener("message", message);
    (live.events || []).forEach(function (kind) { es.addEventListener(kind, message); });
  });
  show();
  state("ready");
})();
