<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue';

import WishMedia from '@/components/WishMedia.vue';
import type { Translation } from '@/invitation/translations';
import { canRecord, RECORDING_LIMIT_SECONDS, startRecording } from '@/invitation/recorder';
import type { RecordedKind, Recording } from '@/invitation/recorder';
import type { ChosenMedia, MediaKind } from '@/types';

const chosen = defineModel<ChosenMedia | null>({ required: true });
/** `kinds` are the attachments the invitation's package lets guests send. */
const props = defineProps<{ t: Translation; disabled: boolean; kinds: MediaKind[] }>();
const offers = (kind: MediaKind) => props.kinds.includes(kind);
// Packages add kinds in this order: photos, then voice notes, then videos.
const addText = computed(() =>
    offers('video') ? props.t.addMedia : offers('audio') ? props.t.addPhotoOrVoice : props.t.addPhoto,
);
const emit = defineEmits<{ recording: [] }>();

const MAX_MEGABYTES: Record<MediaKind, number> = { photo: 10, audio: 10, video: 50 };
const ACCEPTS: Record<MediaKind, string> = {
    photo: 'image/jpeg,image/png,image/webp',
    audio: 'audio/*',
    video: 'video/mp4,video/webm,video/quicktime',
};

type Problem = 'none' | 'too_large' | 'unsupported' | 'no_access';
const problem = ref<Problem>('none');

const fileInput = ref<HTMLInputElement | null>(null);
const choosing = ref<MediaKind>('photo');

/* ---------------- Choosing from the phone ---------------- */
function chooseFromPhone(kind: MediaKind) {
    cancelRecording();
    choosing.value = kind;
    problem.value = 'none';
    // Wait for the accept attribute to follow `choosing` before opening the chooser.
    requestAnimationFrame(() => fileInput.value?.click());
}

function fileChosen(event: Event) {
    const input = event.target as HTMLInputElement;
    const file = input.files?.[0];
    input.value = '';
    if (file) choose(choosing.value, file);
}

function choose(kind: MediaKind, file: File) {
    const family = kind === 'photo' ? 'image/' : `${kind}/`;

    if (file.type && !file.type.startsWith(family)) {
        problem.value = 'unsupported';
    } else if (file.size > MAX_MEGABYTES[kind] * 1024 * 1024) {
        problem.value = 'too_large';
    } else {
        problem.value = 'none';
        chosen.value = { kind, file };
    }
}

/* ---------------- Recording in the page ---------------- */
const recordingKind = ref<RecordedKind | null>(null);
const elapsed = ref(0);
const viewfinder = ref<HTMLVideoElement | null>(null);
let recording: Recording | null = null;
let clock: ReturnType<typeof setInterval> | undefined;

async function record(kind: RecordedKind) {
    if (!canRecord(kind)) {
        chooseFromPhone(kind);
        return;
    }

    cancelRecording();
    problem.value = 'none';
    emit('recording');

    try {
        recording = await startRecording(kind);
    } catch {
        problem.value = 'no_access';
        return;
    }

    recordingKind.value = kind;
    elapsed.value = 0;
    clock = setInterval(() => {
        elapsed.value += 1;
        if (elapsed.value >= RECORDING_LIMIT_SECONDS[kind]) void finishRecording();
    }, 1000);
}

watch(viewfinder, (video) => {
    if (video && recording) video.srcObject = recording.stream;
});

async function finishRecording() {
    const kind = recordingKind.value;
    if (!recording || !kind) return;

    clearInterval(clock);
    const file = await recording.finish();
    recording = null;
    recordingKind.value = null;
    choose(kind, file);
}

function cancelRecording() {
    clearInterval(clock);
    recording?.cancel();
    recording = null;
    recordingKind.value = null;
}

const timer = computed(() => {
    const limit = recordingKind.value ? RECORDING_LIMIT_SECONDS[recordingKind.value] : 0;
    const clockFace = (seconds: number) => `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;

    return `${clockFace(elapsed.value)} / ${clockFace(limit)}`;
});

/* ---------------- Preview of what was chosen ---------------- */
const previewUrl = ref<string | null>(null);

watch(
    chosen,
    (media) => {
        if (previewUrl.value) URL.revokeObjectURL(previewUrl.value);
        previewUrl.value = media ? URL.createObjectURL(media.file) : null;
    },
    { immediate: true },
);

const chosenSize = computed(() => (chosen.value ? `${(chosen.value.file.size / 1024 / 1024).toFixed(1)} MB` : ''));

const problemText = computed(() => {
    if (problem.value === 'too_large') return props.t.mediaTooLarge;
    if (problem.value === 'unsupported') return props.t.mediaUnsupported;
    if (problem.value === 'no_access') return props.t.mediaNoAccess;

    return '';
});

onBeforeUnmount(() => {
    cancelRecording();
    if (previewUrl.value) URL.revokeObjectURL(previewUrl.value);
});

const option =
    'inline-flex min-h-11 cursor-pointer items-center gap-2 rounded-(--radius-button) border border-gold-light bg-card px-3.5 py-2 text-sm text-gold focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50';
const action =
    'min-h-11 cursor-pointer rounded-(--radius-button) border border-gold px-5 py-2.5 text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const icon = 'size-4.5 flex-none fill-none stroke-current stroke-[1.6] [stroke-linecap:round] [stroke-linejoin:round]';
const quiet =
    'inline-flex min-h-11 cursor-pointer items-center text-sm text-muted underline underline-offset-2 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
</script>

<template>
    <div class="grid gap-2.5 rounded-(--radius-field) border border-dashed border-line p-3.5">
        <p class="text-[13px] text-muted">{{ addText }}</p>

        <input ref="fileInput" type="file" class="hidden" :accept="ACCEPTS[choosing]" @change="fileChosen" />

        <!-- Recording -->
        <div v-if="recordingKind" class="grid justify-items-center gap-2.5" data-testid="recorder">
            <video
                v-if="recordingKind === 'video'"
                ref="viewfinder"
                autoplay
                muted
                playsinline
                class="aspect-4/3 w-full max-w-xs -scale-x-100 rounded-lg bg-ink object-cover"
            ></video>
            <p class="m-0 flex items-center gap-2 text-sm text-rose" role="status">
                <span class="size-2.5 animate-pulse rounded-full bg-rose" aria-hidden="true"></span>
                {{ t.recording }} <span class="tabular-nums" dir="ltr">{{ timer }}</span>
            </p>
            <div class="flex flex-wrap justify-center gap-2">
                <button type="button" :class="[action, 'bg-gold text-card']" @click="finishRecording">
                    {{ t.stopRecording }}
                </button>
                <button type="button" :class="[action, 'text-gold']" @click="cancelRecording">{{ t.cancel }}</button>
            </div>
        </div>

        <!-- Chosen -->
        <div v-else-if="chosen && previewUrl" class="grid gap-2" data-testid="chosen-media">
            <WishMedia :kind="chosen.kind" :url="previewUrl" :label="t.yourMedia" />
            <div class="flex flex-wrap items-center justify-between gap-2 text-[13px] text-muted">
                <span dir="ltr" class="tabular-nums">{{ chosenSize }}</span>
                <button type="button" :class="quiet" :disabled="disabled" @click="chosen = null">
                    {{ t.removeMedia }}
                </button>
            </div>
        </div>

        <!-- Nothing yet -->
        <template v-else>
            <div class="flex flex-wrap gap-2">
                <button v-if="offers('photo')" type="button" :class="option" :disabled="disabled" @click="chooseFromPhone('photo')">
                    <svg viewBox="0 0 24 24" :class="icon" aria-hidden="true">
                        <path d="M4 8h3l1.5-2h7L17 8h3v11H4z" />
                        <circle cx="12" cy="13" r="3.5" />
                    </svg>
                    {{ t.photo }}
                </button>
                <button v-if="offers('audio')" type="button" :class="option" :disabled="disabled" @click="record('audio')">
                    <svg viewBox="0 0 24 24" :class="icon" aria-hidden="true">
                        <rect x="9" y="3" width="6" height="11" rx="3" />
                        <path d="M5.5 11a6.5 6.5 0 0 0 13 0M12 17.500V21" />
                    </svg>
                    {{ t.voiceNote }}
                </button>
                <button v-if="offers('video')" type="button" :class="option" :disabled="disabled" @click="record('video')">
                    <svg viewBox="0 0 24 24" :class="icon" aria-hidden="true">
                        <rect x="3" y="6" width="12" height="12" rx="2" />
                        <path d="m15 10.500 6-3.500v10l-6-3.500z" />
                    </svg>
                    {{ t.video }}
                </button>
            </div>
            <p v-if="offers('audio') || offers('video')" class="m-0 text-[13px] text-muted">
                {{ offers('video') ? t.mediaLimits : t.voiceLimits }}
                <button v-if="offers('audio')" type="button" :class="quiet" :disabled="disabled" @click="chooseFromPhone('audio')">
                    {{ t.chooseAudio }}
                </button>
                <template v-if="offers('audio') && offers('video')">·</template>
                <button v-if="offers('video')" type="button" :class="quiet" :disabled="disabled" @click="chooseFromPhone('video')">
                    {{ t.chooseVideo }}
                </button>
            </p>
        </template>

        <p v-if="problemText" class="m-0 text-sm text-rose" role="alert">{{ problemText }}</p>
    </div>
</template>
