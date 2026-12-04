(() => {
  "use strict";

  const slides = [...document.querySelectorAll(".slide")];
  const progress = document.querySelector("[data-progress]");
  const previous = document.querySelector("[data-previous]");
  const next = document.querySelector("[data-next]");
  const reducedMotion = window.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
  let current = 0;
  let currentStep = 0;
  let leavingTimer = null;

  function setupAnimations() {
    document.querySelectorAll("[data-delay]").forEach((el) => {
      const ms = Number.parseFloat(el.getAttribute("data-delay"));
      if (Number.isFinite(ms) && ms >= 0) {
        el.style.setProperty("--anim-delay", `${Math.min(ms, 4000)}ms`);
      }
    });

    document.querySelectorAll("[data-duration]").forEach((el) => {
      const ms = Number.parseFloat(el.getAttribute("data-duration"));
      if (Number.isFinite(ms) && ms > 0) {
        el.style.setProperty("--anim-duration", `${Math.min(ms, 6000)}ms`);
      }
    });

    document.querySelectorAll('[data-anim="draw"]').forEach((el) => {
      if (typeof el.getTotalLength === "function") {
        try {
          const length = Math.ceil(el.getTotalLength());
          if (length > 0) {
            el.style.setProperty("--path-len", String(length));
            el.style.strokeDasharray = String(length);
          }
        } catch {
          // Ignore elements not yet measurable.
        }
      }
    });
  }

  function getSlideSteps(slide) {
    const nums = new Set();
    slide.querySelectorAll("[data-step]").forEach((el) => {
      const n = Number.parseInt(el.getAttribute("data-step"), 10);
      if (Number.isInteger(n) && n > 0) nums.add(n);
    });
    return [...nums].sort((a, b) => a - b);
  }

  function applyStepState(slide, stepIndex) {
    const steps = getSlideSteps(slide);
    const threshold = stepIndex > 0 ? (steps[Math.min(stepIndex, steps.length) - 1] ?? 0) : 0;
    slide.querySelectorAll("[data-step]").forEach((el) => {
      const n = Number.parseInt(el.getAttribute("data-step"), 10);
      el.toggleAttribute("data-revealed", !Number.isInteger(n) || n <= threshold);
    });
  }

  function animateCounters(slide) {
    slide.querySelectorAll("[data-count-to]").forEach((el) => {
      const target = Number.parseFloat(el.getAttribute("data-count-to"));
      if (!Number.isFinite(target)) return;
      const prefix = el.getAttribute("data-prefix") ?? "";
      const suffix = el.getAttribute("data-suffix") ?? "";
      const decimalsAttr = Number.parseInt(el.getAttribute("data-decimals") ?? "", 10);
      const decimals = Number.isInteger(decimalsAttr) && decimalsAttr >= 0
        ? Math.min(decimalsAttr, 4)
        : (String(el.getAttribute("data-count-to")).split(".")[1]?.length ?? 0);

      const format = (val) => `${prefix}${val.toLocaleString(undefined, {
        minimumFractionDigits: decimals,
        maximumFractionDigits: decimals,
      })}${suffix}`;

      if (reducedMotion) {
        el.textContent = format(target);
        return;
      }

      const duration = 850;
      const start = performance.now();
      const tick = (now) => {
        if (!slide.hasAttribute("data-active")) return;
        const t = Math.min(1, (now - start) / duration);
        const eased = 1 - Math.pow(1 - t, 3);
        el.textContent = format(target * eased);
        if (t < 1) requestAnimationFrame(tick);
      };
      el.textContent = format(0);
      requestAnimationFrame(tick);
    });
  }

  function updateControls() {
    const activeSlide = slides[current];
    const totalSteps = activeSlide ? getSlideSteps(activeSlide).length : 0;
    progress.value = totalSteps > 0 && currentStep < totalSteps
      ? `${current + 1} / ${slides.length} · ${currentStep}/${totalSteps}`
      : `${current + 1} / ${slides.length}`;
    previous.disabled = current === 0 && currentStep === 0;
    next.disabled = current === slides.length - 1 && currentStep >= totalSteps;
  }

  function showSlide(index, { revealAll = true, direction = null } = {}) {
    if (slides.length === 0) return;
    const prevIndex = current;
    const target = Math.max(0, Math.min(index, slides.length - 1));
    const dir = direction ?? (target < prevIndex ? "backward" : "forward");

    if (leavingTimer) {
      clearTimeout(leavingTimer);
      leavingTimer = null;
    }

    slides.forEach((slide, position) => {
      slide.removeAttribute("data-leaving");
      slide.dataset.direction = dir;
      if (position === prevIndex && prevIndex !== target) {
        slide.setAttribute("data-leaving", "");
      }
      const active = position === target;
      slide.toggleAttribute("data-active", active);
      slide.inert = !active;
      slide.setAttribute("aria-hidden", String(!active));
    });

    current = target;
    const activeSlide = slides[current];
    const steps = getSlideSteps(activeSlide);
    currentStep = revealAll ? steps.length : 0;
    applyStepState(activeSlide, currentStep);
    animateCounters(activeSlide);

    if (prevIndex !== target) {
      leavingTimer = setTimeout(() => {
        slides[prevIndex]?.removeAttribute("data-leaving");
      }, 760);
    }

    updateControls();
    if (window.parent !== window) {
      window.parent.postMessage({ type: "powerplay:position", index: current }, "*");
    }
  }

  function stepForward() {
    const activeSlide = slides[current];
    if (!activeSlide) return;
    const steps = getSlideSteps(activeSlide);
    if (currentStep < steps.length) {
      currentStep += 1;
      applyStepState(activeSlide, currentStep);
      updateControls();
      return;
    }
    if (current < slides.length - 1) {
      showSlide(current + 1, { revealAll: false, direction: "forward" });
    }
  }

  function stepBackward() {
    const activeSlide = slides[current];
    if (!activeSlide) return;
    if (currentStep > 0) {
      currentStep -= 1;
      applyStepState(activeSlide, currentStep);
      updateControls();
      return;
    }
    if (current > 0) {
      showSlide(current - 1, { revealAll: true, direction: "backward" });
    }
  }

  previous.addEventListener("click", stepBackward);
  next.addEventListener("click", stepForward);
  window.addEventListener("keydown", (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === "ArrowRight" || event.key === "PageDown" || event.key === " ") {
      event.preventDefault();
      stepForward();
      return;
    }
    if (event.key === "ArrowLeft" || event.key === "PageUp") {
      event.preventDefault();
      stepBackward();
      return;
    }
    if (event.key === "Home") {
      event.preventDefault();
      showSlide(0, { revealAll: true, direction: "backward" });
    } else if (event.key === "End") {
      event.preventDefault();
      showSlide(slides.length - 1, { revealAll: true, direction: "forward" });
    }
  });
  window.addEventListener("message", (event) => {
    if (event.source !== window.parent || window.parent === window) return;
    const { type, index } = event.data ?? {};
    if (type === "powerplay:show" && Number.isInteger(index)) {
      showSlide(index, { revealAll: true });
    }
  });

  setupAnimations();
  showSlide(0, { revealAll: true, direction: "forward" });
})();
