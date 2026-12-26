// The front page's pictures. Without this script a picture opens as a file, the comparisons
// sit side by side and the clips play from their own controls.
(function () {
  // A click on a picture enlarges it.
  var dialog;
  document.querySelectorAll("a.shot").forEach(function (link) {
    link.addEventListener("click", function (e) {
      if (e.ctrlKey || e.metaKey || e.shiftKey || !window.HTMLDialogElement) return;
      e.preventDefault();
      if (!dialog) {
        dialog = document.createElement("dialog");
        dialog.className = "lightbox";
        dialog.innerHTML = '<img alt=""><div><a download>Download</a><button class="copy" type="button">Close</button></div>';
        document.body.appendChild(dialog);
        dialog.querySelector("button").addEventListener("click", function () { dialog.close(); });
        dialog.addEventListener("click", function (e) { if (e.target === dialog) dialog.close(); });
      }
      var img = dialog.querySelector("img"), href = link.getAttribute("href");
      img.src = href;
      img.alt = link.querySelector("img").alt;
      dialog.querySelector("a").href = href;
      dialog.querySelector("a").setAttribute("download", "rusttd6-" + href.split("/").pop());
      dialog.showModal();
    });
  });

  // The pictures: arrows, dots and arrow keys; they change by themselves until the visitor touches them.
  document.querySelectorAll(".carousel").forEach(function (box) {
    var list = box.querySelector(".slides"), slides = list.children, count = slides.length;
    var still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    var current = 0, stopped = still, over = false, visible = false, dots = [];
    function button(cls, label, text, run) {
      var b = document.createElement("button");
      b.type = "button";
      b.className = cls;
      b.setAttribute("aria-label", label);
      b.textContent = text;
      b.addEventListener("click", function () { stopped = true; run(); });
      return b;
    }
    // A picture is asked for just before it is shown.
    function load(i) {
      var img = slides[(i + count) % count].querySelector("img");
      if (img) img.loading = "eager";
    }
    function mark(i) {
      current = i;
      dots.forEach(function (dot, n) { dot.setAttribute("aria-current", n === i ? "true" : "false"); });
    }
    function show(i) {
      i = (i + count) % count;
      load(i);
      list.scrollTo({ left: slides[i].offsetLeft - slides[0].offsetLeft, behavior: still ? "auto" : "smooth" });
      mark(i);
    }
    var row = document.createElement("div");
    row.className = "dots";
    Array.prototype.forEach.call(slides, function (slide, i) {
      dots.push(row.appendChild(button("dot", "Picture " + (i + 1) + " of " + count, "", function () { show(i); })));
    });
    box.appendChild(button("arrow prev", "Previous picture", "\u2039", function () { show(current - 1); }));
    box.appendChild(button("arrow next", "Next picture", "\u203a", function () { show(current + 1); }));
    box.appendChild(row);
    // Always from the first slide (a reload may restore an old scroll position).
    list.scrollLeft = 0;
    mark(0);
    // Only a swipe or a wheel moves the choice; any other scroll (a width change, scroll snapping)
    // goes back to the slide last chosen.
    var swiping = false, settle;
    function realign() {
      list.scrollTo({ left: slides[current].offsetLeft - slides[0].offsetLeft, behavior: "auto" });
    }
    ["touchstart", "pointerdown", "wheel"].forEach(function (name) {
      list.addEventListener(name, function () { swiping = true; stopped = true; }, { passive: true });
    });
    list.addEventListener("scroll", function () {
      clearTimeout(settle);
      settle = setTimeout(function () {
        if (swiping) mark(Math.round(list.scrollLeft / list.clientWidth));
        swiping = false;
      }, 150);
    });
    if (window.ResizeObserver) {
      new ResizeObserver(function () { swiping = false; clearTimeout(settle); realign(); }).observe(list);
    } else {
      window.addEventListener("resize", realign);
    }
    box.addEventListener("keydown", function (e) {
      if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
      e.preventDefault();
      stopped = true;
      show(current + (e.key === "ArrowRight" ? 1 : -1));
    });
    box.addEventListener("pointerdown", function () { stopped = true; load(current + 1); load(current - 1); });
    box.addEventListener("pointerenter", function () { over = true; });
    box.addEventListener("pointerleave", function () { over = false; });
    if (window.IntersectionObserver) {
      new IntersectionObserver(function (entries) { visible = entries[0].isIntersecting; }, { threshold: 0.5 }).observe(box);
    }
    setInterval(function () {
      if (!stopped && !over && visible && !document.hidden && !box.contains(document.activeElement)) show(current + 1);
    }, 6000);
    // The next one is fetched half way through the wait.
    setTimeout(function () {
      setInterval(function () { if (!stopped && visible) load(current + 1); }, 6000);
    }, 4000);
  });

  // The comparisons become one picture with a slider.
  document.querySelectorAll(".compare-box").forEach(function (box) {
    var range = box.querySelector("input");
    box.classList.add("slide");
    range.hidden = false;
    range.addEventListener("input", function () { box.style.setProperty("--pos", range.value + "%"); });
  });

  // A clip loads and plays once it is on screen, and pauses when it leaves.
  if (window.IntersectionObserver && !window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
    var seen = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        var video = entry.target;
        if (!entry.isIntersecting) video.pause();
        else { var play = video.play(); if (play) play.catch(function () {}); }
      });
    }, { threshold: 0.5 });
    document.querySelectorAll("video").forEach(function (video) { seen.observe(video); });
  }
})();
