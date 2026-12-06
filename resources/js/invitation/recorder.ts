/* Records a voice note or a short video in the page. Phones without MediaRecorder fall back to their own chooser. */
export type RecordedKind = 'audio' | 'video';

export interface Recording {
    stream: MediaStream;
    /** Stop and get the recording as a file. */
    finish(): Promise<File>;
    /** Stop and throw the recording away. */
    cancel(): void;
}

// MP4 plays everywhere, so prefer it where the browser can record it; WebM is the fallback.
const FORMATS: Record<RecordedKind, Array<{ mime: string; extension: string }>> = {
    audio: [
        { mime: 'audio/mp4', extension: 'm4a' },
        { mime: 'audio/webm;codecs=opus', extension: 'webm' },
        { mime: 'audio/webm', extension: 'webm' },
    ],
    video: [
        { mime: 'video/mp4', extension: 'mp4' },
        { mime: 'video/webm;codecs=vp8,opus', extension: 'webm' },
        { mime: 'video/webm', extension: 'webm' },
    ],
};

export const RECORDING_LIMIT_SECONDS: Record<RecordedKind, number> = { audio: 120, video: 30 };

function formatFor(kind: RecordedKind) {
    return FORMATS[kind].find((format) => MediaRecorder.isTypeSupported(format.mime));
}

export function canRecord(kind: RecordedKind): boolean {
    return (
        typeof MediaRecorder !== 'undefined' &&
        typeof navigator.mediaDevices?.getUserMedia === 'function' &&
        formatFor(kind) !== undefined
    );
}

export async function startRecording(kind: RecordedKind): Promise<Recording> {
    const format = formatFor(kind);
    if (!format) throw new Error('Recording is not supported in this browser.');

    const stream = await navigator.mediaDevices.getUserMedia({
        audio: true,
        video: kind === 'video' ? { facingMode: 'user', width: { ideal: 640 }, height: { ideal: 480 } } : false,
    });

    const recorder = new MediaRecorder(stream, {
        mimeType: format.mime,
        audioBitsPerSecond: 64_000,
        videoBitsPerSecond: 1_500_000,
    });
    const chunks: Blob[] = [];

    recorder.addEventListener('dataavailable', (event) => {
        if (event.data.size) chunks.push(event.data);
    });
    recorder.start(1000);

    const release = () => stream.getTracks().forEach((track) => track.stop());

    return {
        stream,
        finish: () =>
            new Promise<File>((resolve) => {
                recorder.addEventListener(
                    'stop',
                    () => {
                        release();
                        const type = format.mime.split(';')[0];
                        const name = `${kind === 'audio' ? 'voice-note' : 'video'}.${format.extension}`;
                        resolve(new File(chunks, name, { type }));
                    },
                    { once: true },
                );
                recorder.stop();
            }),
        cancel: () => {
            if (recorder.state !== 'inactive') recorder.stop();
            release();
        },
    };
}
