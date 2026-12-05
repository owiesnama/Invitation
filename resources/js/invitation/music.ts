/* An original, gently plucked piece generated live in the browser (D Nahawand, about 66 BPM). */
type Note = [beat: number, midi: number];

const BEAT = 60 / 66;
const CHORDS = [
    [50, 53, 57],
    [46, 50, 53],
    [43, 46, 50],
    [45, 49, 52],
];
const MELODY: Note[][] = [
    [[0, 74], [1.5, 76], [2, 77], [3, 76]],
    [[0, 74], [2, 70], [3, 74]],
    [[0, 70], [1, 74], [2, 79], [3, 77]],
    [[0, 76], [1, 73], [2, 76], [3.5, 73]],
    [[0, 69], [1, 74], [2, 77], [3, 81]],
    [[0, 82], [1, 81], [2, 77], [3, 74]],
    [[0, 79], [1, 77], [2, 76], [3, 74]],
    [[0, 73], [2, 76], [3, 69]],
];

const hz = (midi: number) => 440 * Math.pow(2, (midi - 69) / 12);

export function createMusic() {
    let ctx: AudioContext | null = null;
    let master: GainNode;
    let bus: GainNode;
    let timer: ReturnType<typeof setInterval> | null = null;
    let suspendTimer: ReturnType<typeof setTimeout> | undefined;
    let bar = 0;
    let nextTime = 0;

    function setup(): boolean {
        const AudioCtor =
            window.AudioContext ?? (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
        if (!AudioCtor) return false;

        ctx = new AudioCtor();
        master = ctx.createGain();
        master.gain.value = 0;
        bus = ctx.createGain();

        const compressor = ctx.createDynamicsCompressor();
        const length = Math.floor(ctx.sampleRate * 3.2);
        const impulse = ctx.createBuffer(2, length, ctx.sampleRate);
        for (let channel = 0; channel < 2; channel++) {
            const data = impulse.getChannelData(channel);
            for (let i = 0; i < length; i++) data[i] = (Math.random() * 2 - 1) * Math.pow(1 - i / length, 2.6);
        }

        const reverb = ctx.createConvolver();
        reverb.buffer = impulse;
        const wet = ctx.createGain();
        wet.gain.value = 0.5;
        const dry = ctx.createGain();
        dry.gain.value = 0.75;
        const delay = ctx.createDelay(1.5);
        delay.delayTime.value = BEAT * 0.75;
        const feedback = ctx.createGain();
        feedback.gain.value = 0.28;
        const delayWet = ctx.createGain();
        delayWet.gain.value = 0.22;

        bus.connect(dry);
        bus.connect(reverb);
        reverb.connect(wet);
        bus.connect(delay);
        delay.connect(feedback);
        feedback.connect(delay);
        delay.connect(delayWet);
        dry.connect(master);
        wet.connect(master);
        delayWet.connect(master);
        master.connect(compressor);
        compressor.connect(ctx.destination);

        return true;
    }

    function pluck(audio: AudioContext, midi: number, time: number, velocity: number, duration: number) {
        const body = audio.createOscillator();
        const overtone = audio.createOscillator();
        const gain = audio.createGain();
        const overtoneGain = audio.createGain();
        const filter = audio.createBiquadFilter();

        body.type = 'triangle';
        body.frequency.value = hz(midi);
        overtone.type = 'sine';
        overtone.frequency.value = hz(midi) * 2.002;
        overtoneGain.gain.value = 0.3;
        filter.type = 'lowpass';
        filter.frequency.setValueAtTime(3400, time);
        filter.frequency.exponentialRampToValueAtTime(500, time + duration);
        gain.gain.setValueAtTime(0.0001, time);
        gain.gain.linearRampToValueAtTime(velocity, time + 0.01);
        gain.gain.exponentialRampToValueAtTime(0.0001, time + duration);

        body.connect(filter);
        overtone.connect(overtoneGain);
        overtoneGain.connect(filter);
        filter.connect(gain);
        gain.connect(bus);
        body.start(time);
        overtone.start(time);
        body.stop(time + duration + 0.05);
        overtone.stop(time + duration + 0.05);
    }

    function pad(audio: AudioContext, notes: number[], time: number, duration: number) {
        for (const midi of notes) {
            for (const detune of [-7, 7]) {
                const oscillator = audio.createOscillator();
                const gain = audio.createGain();
                const filter = audio.createBiquadFilter();

                oscillator.type = 'sawtooth';
                oscillator.frequency.value = hz(midi);
                oscillator.detune.value = detune;
                filter.type = 'lowpass';
                filter.frequency.value = 650;
                gain.gain.setValueAtTime(0, time);
                gain.gain.linearRampToValueAtTime(0.018, time + duration * 0.45);
                gain.gain.linearRampToValueAtTime(0, time + duration + 0.8);

                oscillator.connect(filter);
                filter.connect(gain);
                gain.connect(bus);
                oscillator.start(time);
                oscillator.stop(time + duration + 0.9);
            }
        }
    }

    function scheduleBar(audio: AudioContext, index: number, time: number) {
        const chord = CHORDS[index % 4];
        const arpeggio = [chord[0] + 12, chord[1] + 12, chord[2] + 12, chord[1] + 12];

        pad(audio, chord, time, BEAT * 4);
        pluck(audio, chord[0] - 12, time, 0.28, BEAT * 4);
        for (let step = 0; step < 8; step++) {
            pluck(audio, arpeggio[step % 4], time + (step * BEAT) / 2, step % 2 ? 0.07 : 0.1, 1.5);
        }
        if (index >= 4) {
            for (const [beat, midi] of MELODY[index % 8]) pluck(audio, midi, time + beat * BEAT, 0.2, 2.8);
        }
    }

    function loop() {
        if (!ctx) return;
        while (nextTime < ctx.currentTime + 0.8) {
            scheduleBar(ctx, bar++, nextTime);
            nextTime += BEAT * 4;
        }
    }

    return {
        async play(): Promise<boolean> {
            if (!ctx && !setup()) return false;
            const audio = ctx!;

            clearTimeout(suspendTimer);
            try {
                await audio.resume();
            } catch {
                return false;
            }
            if (!timer) {
                nextTime = audio.currentTime + 0.1;
                timer = setInterval(loop, 120);
                loop();
            }
            master.gain.cancelScheduledValues(audio.currentTime);
            master.gain.setValueAtTime(master.gain.value, audio.currentTime);
            master.gain.linearRampToValueAtTime(0.9, audio.currentTime + 2.5);

            return true;
        },

        pause() {
            if (!ctx) return;
            const audio = ctx;

            master.gain.cancelScheduledValues(audio.currentTime);
            master.gain.setValueAtTime(master.gain.value, audio.currentTime);
            master.gain.linearRampToValueAtTime(0, audio.currentTime + 1);
            suspendTimer = setTimeout(() => {
                if (timer) clearInterval(timer);
                timer = null;
                void audio.suspend();
            }, 1200);
        },

        dispose() {
            clearTimeout(suspendTimer);
            if (timer) clearInterval(timer);
            timer = null;
            void ctx?.close();
            ctx = null;
        },
    };
}
