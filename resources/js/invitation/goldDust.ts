/* Slow motes in the theme's accent drifting up the page. Returns a function that stops the animation. */
export function startGoldDust(canvas: HTMLCanvasElement): () => void {
    const context = canvas.getContext('2d');
    if (!context) return () => {};

    let width = 0;
    let height = 0;
    let frame = 0;

    const resize = () => {
        const ratio = Math.min(2, window.devicePixelRatio || 1);
        width = window.innerWidth;
        height = window.innerHeight;
        canvas.width = width * ratio;
        canvas.height = height * ratio;
        context.setTransform(ratio, 0, 0, ratio, 0, 0);
    };

    resize();
    window.addEventListener('resize', resize);

    const motes = Array.from({ length: 42 }, () => ({
        x: Math.random() * width,
        y: Math.random() * height,
        radius: 0.6 + Math.random() * 1.8,
        speed: 0.12 + Math.random() * 0.35,
        phase: Math.random() * 6.28,
        drift: (Math.random() - 0.5) * 0.25,
    }));

    const draw = () => {
        context.clearRect(0, 0, width, height);
        const colour = getComputedStyle(canvas).getPropertyValue('--color-gold').trim() || '#c9a048';
        for (const mote of motes) {
            mote.y -= mote.speed;
            mote.x += mote.drift + Math.sin(mote.phase) * 0.15;
            mote.phase += 0.02;
            if (mote.y < -8) {
                mote.y = height + 8;
                mote.x = Math.random() * width;
            }
            const alpha = 0.25 + 0.35 * (0.5 + 0.5 * Math.sin(mote.phase * 2));
            context.beginPath();
            context.globalAlpha = alpha;
            context.fillStyle = colour;
            context.arc(mote.x, mote.y, mote.radius, 0, 6.283);
            context.fill();
        }
        frame = requestAnimationFrame(draw);
    };

    draw();

    return () => {
        cancelAnimationFrame(frame);
        window.removeEventListener('resize', resize);
    };
}
