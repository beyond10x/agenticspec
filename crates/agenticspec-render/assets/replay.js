"use strict";
// The replay of a simulated run over the graph, from the replay file embedded in the page
// (`agenticspec-sim-replay/1`). Every number it shows is read from that file at the time on the
// scrubber: a part's last change of queue length, busy count and spend at or before it, and a link
// that a crossing of the run spans at that time. Playing moves the time forward; nothing else does.
(function () {
  var box = document.getElementById("replay");
  var source = document.getElementById("agenticspec-replay");
  if (!box || !source) return;
  var doc = JSON.parse(source.textContent);
  var runs = doc.runs || [];
  var end = Number(doc.horizon_seconds) || 0;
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
  function times(series) { return series.map(function (p) { return p[0]; }); }
  function byNumber(a, b) { return a - b; }

  runs.forEach(function (r, i) {
    var o = document.createElement("option");
    o.value = String(i);
    o.textContent = label(r);
    pick.appendChild(o);
  });

  var parts = [];
  var links = {};
  var t = 0;
  var playing = false;
  var last = 0;

  function prepare(r) {
    parts = Object.keys(r.parts).sort().map(function (name) {
      var s = r.parts[name];
      return { name: name, counts: s.counts, ct: times(s.counts), spend: s.spend, st: times(s.spend), row: null };
    });
    links = {};
    r.crossings.forEach(function (c) {
      var key = c[0] + "\u0000" + c[1];
      var l = links[key] || (links[key] = { starts: [], ends: [] });
      l.starts.push(c[2]);
      l.ends.push(c[3]);
    });
    Object.keys(links).forEach(function (k) {
      links[k].starts.sort(byNumber);
      links[k].ends.sort(byNumber);
    });
    body.textContent = "";
    parts.forEach(function (p) {
      var tr = document.createElement("tr");
      tr.setAttribute("data-replay-part", p.name);
      var th = document.createElement("th");
      th.scope = "row";
      th.textContent = p.name;
      tr.appendChild(th);
      for (var i = 0; i < 3; i++) tr.appendChild(document.createElement("td"));
      body.appendChild(tr);
      p.row = tr;
    });
  }

  function show() {
    box.setAttribute("data-t", String(t));
    scrub.value = String(t);
    clock.textContent = hms(t) + " of " + hms(end);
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

  playButton.addEventListener("click", function () {
    if (playing) return;
    if (t >= end) t = 0;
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
    show();
  });
  pick.addEventListener("change", function () {
    prepare(runs[Number(pick.value)]);
    show();
  });

  scrub.max = String(end);
  var first = 0;
  runs.forEach(function (r, i) { if (r.events) first = i; });
  pick.value = String(first);
  if (runs.length) prepare(runs[first]);
  show();
  state("ready");
})();
