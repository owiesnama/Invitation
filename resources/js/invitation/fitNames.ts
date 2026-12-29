import { nextTick, onBeforeUnmount, onMounted, watch, type WatchSource } from 'vue';

/* A theme sets the couple's names large. A word too long for the screen would be broken in the middle, so the names
   shrink, in each theme's own font, letter spacing and case, until no word of theirs runs onto a second line. They stop at
   half the theme's size; a word that still doesn't fit is broken. */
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

const SMALLEST = 0.5;

function fitName(name: HTMLElement) {
    name.style.fontSize = '';
    const full = parseFloat(getComputedStyle(name).fontSize);

    // Measured on the page as laid out, since a name's line may be a grid track or a frame no wider than the name.
    for (let size = full; brokenWord(name) && size > full * SMALLEST; ) {
        size = Math.max(full * SMALLEST, size * 0.92);
        name.style.fontSize = `${size}px`;
    }
}

/* Whether a word of the name runs onto a second line. Arabic calligraphy lifts letters within one line, so only
   pieces a line apart count. */
function brokenWord(name: HTMLElement) {
    const line = parseFloat(getComputedStyle(name).fontSize) * 0.9;
    const text = document.createTreeWalker(name, NodeFilter.SHOW_TEXT);
    for (let node = text.nextNode() as Text | null; node; node = text.nextNode() as Text | null) {
        for (const word of node.data.matchAll(/[^\s-]+/g)) {
            const range = document.createRange();
            range.setStart(node, word.index);
            range.setEnd(node, word.index + word[0].length);
            const tops = [...range.getClientRects()].filter((piece) => piece.width > 0).map((piece) => piece.top);
            if (tops.length > 1 && Math.max(...tops) - Math.min(...tops) > line) return true;
        }
    }
    return false;
}
