// Deadlock patch diffs: filter the changes on a patch page by group, by the notes check and by
// text. Every change is in the HTML; this only hides rows. No dependencies, nothing stored.
(function () {
  var bar = document.querySelector(".pd-bar");
  if (!bar) return;
  var input = bar.querySelector(".pd-q");
  var status = bar.querySelector(".pd-status");
  var tabs = Array.prototype.slice.call(bar.querySelectorAll(".pd-tab"));
  var groups = Array.prototype.slice.call(document.querySelectorAll(".pd-group"));
  var empty = document.querySelector(".pd-empty");
  var toc = {};
  Array.prototype.forEach.call(document.querySelectorAll(".pd-toc li[data-t]"), function (li) {
    toc[li.getAttribute("data-t")] = li;
  });
  var mode = "all";
  var total = document.querySelectorAll(".pd-r").length;

  function apply() {
    var terms = input.value.toLowerCase().split(/\s+/).filter(Boolean);
    var shown = 0;
    groups.forEach(function (g) {
      var gkey = g.getAttribute("data-g");
      var groupHidden = mode !== "all" && mode !== "not_in_notes" && mode !== gkey;
      var gShown = 0;
      Array.prototype.forEach.call(g.querySelectorAll(".pd-ent"), function (ent) {
        var eShown = 0;
        Array.prototype.forEach.call(ent.querySelectorAll("tbody"), function (tb) {
          var tShown = 0;
          Array.prototype.forEach.call(tb.querySelectorAll(".pd-r"), function (r) {
            var ok = !groupHidden;
            if (ok && mode === "not_in_notes") ok = r.getAttribute("data-n") === "not_in_notes";
            if (ok && terms.length) {
              var s = r.getAttribute("data-s");
              for (var i = 0; i < terms.length; i++) if (s.indexOf(terms[i]) === -1) { ok = false; break; }
            }
            r.hidden = !ok;
            if (ok) tShown++;
          });
          tb.hidden = tShown === 0;
          eShown += tShown;
        });
        ent.hidden = eShown === 0;
        if (toc[ent.id]) toc[ent.id].hidden = eShown === 0;
        gShown += eShown;
      });
      g.hidden = gShown === 0;
      shown += gShown;
    });
    if (empty) empty.hidden = shown !== 0;
    status.textContent = shown === total ? total + " changes" : shown + " of " + total + " changes";
  }

  tabs.forEach(function (t) {
    t.addEventListener("click", function () {
      mode = t.getAttribute("data-f");
      tabs.forEach(function (o) { o.setAttribute("aria-pressed", o === t ? "true" : "false"); });
      apply();
    });
  });
  var timer;
  input.addEventListener("input", function () {
    clearTimeout(timer);
    timer = setTimeout(apply, 60);
  });
  input.addEventListener("keydown", function (e) {
    if (e.key === "Escape" && input.value) { input.value = ""; apply(); }
  });
  // A shared link to one change or hero must land on it even after a filter was used.
  window.addEventListener("hashchange", function () {
    var el = document.getElementById(decodeURIComponent(location.hash.slice(1)));
    if (el && el.closest(".pd-main") && (el.hidden || el.closest("[hidden]"))) {
      input.value = "";
      mode = "all";
      tabs.forEach(function (o) { o.setAttribute("aria-pressed", o.getAttribute("data-f") === "all" ? "true" : "false"); });
      apply();
      el.scrollIntoView();
    }
  });
  apply();
})();
