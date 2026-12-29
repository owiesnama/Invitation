import { nextTick, onBeforeUnmount, onMounted, watch, type WatchSource } from 'vue';

/* A theme sets the couple's names large. A word too long for the screen would be broken in the middle, so the names
   shrink, in each theme's own font, letter spacing and case, until their longest word fits on a line. */
export function fitNames(source: WatchSource) {
    let frame = 0;
    const fit = () => {
        cancelAnimationFrame(frame);
        frame = requestAnimationFrame(() => document.querySelectorAll<HTMLElement>('.couple-name').forEach(fitName));
    };

    const lang = new MutationObserver(fit);
    onMounted(() => {
        fit();
        document.fonts.addEventListener('loadingdone', fit);
        window.addEventListener('resize', fit);
        lang.observe(document.documentElement, { attributes: true, attributeFilter: ['lang'] });
    });
    watch(source, () => nextTick(fit), { deep: true });
    onBeforeUnmount(() => {
        cancelAnimationFrame(frame);
        window.removeEventListener('resize', fit);
        document.fonts.removeEventListener('loadingdone', fit);
        lang.disconnect();
    });
}

function fitName(name: HTMLElement) {
    name.style.fontSize = '';
    const longest = (name.textContent ?? '').split(/\s+/).reduce((a, b) => (b.length > a.length ? b : a), '');
    // A little short of the line, for italic overhangs and the letter spacing after the last letter.
    const room = roomFor(name) * 0.95;
    if (!longest || !room) return;

    const word = name.cloneNode() as HTMLElement;
    word.textContent = longest;
    Object.assign(word.style, { position: 'absolute', visibility: 'hidden', whiteSpace: 'nowrap', width: 'auto', maxWidth: 'none' });
    name.parentElement!.append(word);
    const width = word.getBoundingClientRect().width;
    word.remove();

    if (width > room) name.style.fontSize = `${(parseFloat(getComputedStyle(name).fontSize) * room) / width}px`;
}

/* The width of the line the name sits on: its own box if it is a block, else the nearest block it is in. */
function roomFor(name: HTMLElement) {
    for (let box: HTMLElement | null = name; box; box = box.parentElement) {
        const style = getComputedStyle(box);
        if (style.display === 'inline' || style.display === 'contents') continue;
        return box.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    }
    return 0;
}
