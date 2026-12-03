(() => {
  "use strict";

  const slides = [...document.querySelectorAll(".slide")];
  const progress = document.querySelector("[data-progress]");
  const previous = document.querySelector("[data-previous]");
  const next = document.querySelector("[data-next]");
  let current = 0;

  function showSlide(index) {
    current = Math.max(0, Math.min(index, slides.length - 1));
    slides.forEach((slide, position) => {
      const active = position === current;
      slide.toggleAttribute("data-active", active);
      slide.inert = !active;
      slide.setAttribute("aria-hidden", String(!active));
    });
    progress.value = `${current + 1} / ${slides.length}`;
    previous.disabled = current === 0;
    next.disabled = current === slides.length - 1;
    if (window.parent !== window) {
      window.parent.postMessage({ type: "powerplay:position", index: current }, "*");
    }
  }

  previous.addEventListener("click", () => showSlide(current - 1));
  next.addEventListener("click", () => showSlide(current + 1));
  window.addEventListener("keydown", (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey) return;
    const destinations = {
      ArrowLeft: current - 1,
      PageUp: current - 1,
      ArrowRight: current + 1,
      PageDown: current + 1,
      Home: 0,
      End: slides.length - 1,
    };
    if (!Object.hasOwn(destinations, event.key)) return;
    event.preventDefault();
    showSlide(destinations[event.key]);
  });
  window.addEventListener("message", (event) => {
    if (event.source !== window.parent || window.parent === window) return;
    const { type, index } = event.data ?? {};
    if (type === "powerplay:show" && Number.isInteger(index)) showSlide(index);
  });
  showSlide(0);
})();
