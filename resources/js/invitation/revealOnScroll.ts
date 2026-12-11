/* Fades sections in as they scroll into view. Returns a function that stops observing. */
export function revealOnScroll(root: HTMLElement): () => void {
    if (!('IntersectionObserver' in window)) return () => {};

    const observer = new IntersectionObserver(
        (entries) => {
            for (const entry of entries) {
                if (!entry.isIntersecting) continue;
                entry.target.classList.remove('pre');
                observer.unobserve(entry.target);
            }
        },
        { threshold: 0.12 },
    );

    root.querySelectorAll('.reveal').forEach((element) => {
        if (element.getBoundingClientRect().top > window.innerHeight * 0.9) {
            element.classList.add('pre');
            observer.observe(element);
        }
    });

    return () => observer.disconnect();
}
