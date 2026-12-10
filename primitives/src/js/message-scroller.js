const viewport = document.getElementById(await dioxus.recv());
if (viewport) {
  let follow = true;
  viewport.addEventListener("scroll", () => {
    follow = viewport.scrollHeight - viewport.scrollTop - viewport.clientHeight < 4;
  }, { passive: true });
  const observer = new ResizeObserver(() => {
    if (follow) viewport.scrollTop = viewport.scrollHeight;
  });
  observer.observe(viewport.firstElementChild);
}
