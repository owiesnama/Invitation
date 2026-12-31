<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

import type { MusicChoice } from '@/invitation/music';

const props = defineProps<{
    /** Where the photo is served for the preview, if there is one. */
    photo: string | null;
    music: string | null;
    /** The invitation's dashboard address, under which both are saved. */
    base: string;
    /** Whether the package includes music; without, guests hear none and only `none` may be chosen. */
    musicAllowed: boolean;
    /** Which package includes music, or that this one doesn't. */
    musicNote: string | null;
}>();

const MOST_MEGABYTES = 10;
const TYPES = ['image/jpeg', 'image/png', 'image/webp'];

const upload = useForm<{ photo: File | null }>({ photo: null });
const problem = ref<'none' | 'type' | 'size' | 'pixels' | 'refused' | 'storage' | 'busy'>('none');
const input = ref<HTMLInputElement>();

function choosePhoto(event: Event) {
    const file = (event.target as HTMLInputElement).files?.[0];
    if (!file) return;

    // Checked here too, so a wrong file is refused before it is sent.
    if (!TYPES.includes(file.type)) return (problem.value = 'type');
    if (file.size > MOST_MEGABYTES * 1024 * 1024) return (problem.value = 'size');

    problem.value = 'none';
    upload.photo = file;
    upload.post(`${props.base}/photo`, {
        preserveScroll: true,
        preserveState: true,
        forceFormData: true,
        onError: (errors) => {
            if (errors.photo === 'too_many_pixels') problem.value = 'pixels';
            else if (errors.photo === 'unreadable') problem.value = 'refused';
            else if (errors.photo === 'storage_full') problem.value = 'storage';
            else if (errors.photo === 'busy') problem.value = 'busy';
            // The browser checked the type and size already, so the server found it is another format.
            else problem.value = 'type';
        },
        onFinish: () => {
            upload.reset();
            if (input.value) input.value.value = '';
        },
    });
}

const removing = ref(false);

function removePhoto() {
    removing.value = true;
    router.delete(`${props.base}/photo`, {
        preserveScroll: true,
        preserveState: true,
        onSuccess: () => (problem.value = 'none'),
        onFinish: () => (removing.value = false),
    });
}

const PIECES: { key: MusicChoice; ar: string; en: string }[] = [
    { key: 'nahawand', ar: 'نهاوند هادئ', en: 'Calm, in Nahawand' },
    { key: 'ajam', ar: 'عجم مبهج', en: 'Bright, in Ajam' },
    { key: 'hijaz', ar: 'حجاز حالم', en: 'Longing, in Hijaz' },
    { key: 'music-box', ar: 'صندوق موسيقى', en: 'Music box' },
    { key: 'none', ar: 'بلا موسيقى', en: 'No music' },
];

const savingMusic = ref(false);
const musicFailed = ref(false);

function chooseMusic(music: MusicChoice) {
    savingMusic.value = true;
    musicFailed.value = false;

    router.patch(
        `${props.base}/music`,
        { music },
        {
            preserveScroll: true,
            preserveState: true,
            onError: () => (musicFailed.value = true),
            onFinish: () => (savingMusic.value = false),
        },
    );
}

const button =
    'inline-flex cursor-pointer items-center justify-center rounded-full border border-gold px-4.5 py-1.5 text-sm font-medium whitespace-nowrap focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-wait disabled:opacity-50';
const option =
    'grid cursor-pointer gap-0.5 rounded-lg border bg-paper p-2 text-start focus-visible:outline-2 focus-visible:outline-gold disabled:cursor-wait';
</script>

<template>
    <section class="grid gap-5 rounded-lg border border-line bg-card px-4.5 py-5" aria-labelledby="photo-music-heading">
        <div>
            <h2 id="photo-music-heading" class="font-display-ar text-2xl leading-snug text-gold">الصورة والموسيقى</h2>
            <p class="text-sm text-muted">تُحفظ فوراً، ويراها ضيوفك ما دامت الدعوة منشورة.</p>
        </div>

        <div class="grid gap-3">
            <h3 class="text-sm font-bold">صورتكما</h3>
            <img v-if="photo" :src="photo" alt="صورة الدعوة" class="max-h-48 w-fit rounded-lg border border-line object-contain" />
            <p class="text-sm text-muted">
                صورة واحدة بصيغة JPEG أو PNG أو WebP، حتى {{ MOST_MEGABYTES }} ميغابايت. نحذف منها بيانات الموقع والجهاز قبل حفظها.
            </p>
            <div class="flex flex-wrap items-center gap-2">
                <label :class="[button, 'text-gold', { 'pointer-events-none opacity-50': upload.processing }]">
                    {{ upload.processing ? `جارٍ الرفع… ${upload.progress?.percentage ?? 0}%` : photo ? 'غيّر الصورة' : 'أضف صورة' }}
                    <input
                        ref="input"
                        type="file"
                        name="photo"
                        accept="image/jpeg,image/png,image/webp"
                        class="sr-only"
                        :disabled="upload.processing"
                        @change="choosePhoto"
                    />
                </label>
                <button v-if="photo" type="button" :class="[button, 'border-rose text-rose']" :disabled="removing" @click="removePhoto">
                    احذف الصورة
                </button>
            </div>
            <p v-if="problem !== 'none'" class="text-sm text-rose" role="alert">
                <template v-if="problem === 'type'">اختر صورة بصيغة JPEG أو PNG أو WebP.</template>
                <template v-else-if="problem === 'size'">الصورة أكبر من {{ MOST_MEGABYTES }} ميغابايت. اختر صورة أصغر.</template>
                <template v-else-if="problem === 'busy'">تُعالَج صور كثيرة الآن. حاول مجدداً بعد قليل.</template>
                <template v-else-if="problem === 'storage'">لا تتسع مساحة باقتك لهذه الصورة. اختر صورة أصغر، أو رقِّ باقتك من صفحة الدعوة.</template>
                <template v-else-if="problem === 'pixels'">أبعاد الصورة أكبر مما تلتقطه أي كاميرا. اختر صورة أصغر.</template>
                <template v-else>تعذّرت قراءة الصورة. اختر صورة أخرى بصيغة JPEG أو PNG أو WebP.</template>
            </p>
        </div>

        <div class="grid gap-2">
            <h3 class="text-sm font-bold">الموسيقى</h3>
            <p class="text-sm text-muted">ألحان أصلية يعزفها المتصفح. لا تبدأ إلا حين يضغط الضيف زر الموسيقى، وتستطيع تجربتها في المعاينة.</p>
            <p v-if="musicNote" class="text-sm text-rose" data-package-note>
                {{ musicNote }}<template v-if="!musicAllowed">، فلا يسمع الضيوف موسيقى.</template>
            </p>
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-3" role="group" aria-label="الموسيقى">
                <button
                    v-for="piece in PIECES"
                    :key="piece.key"
                    type="button"
                    :class="[option, piece.key === (music ?? 'nahawand') ? 'border-gold ring-2 ring-gold-light' : 'border-line hover:border-gold-light']"
                    :aria-pressed="piece.key === (music ?? 'nahawand')"
                    :disabled="savingMusic || (!musicAllowed && piece.key !== 'none')"
                    :data-music="piece.key"
                    @click="chooseMusic(piece.key)"
                >
                    <span class="truncate text-sm font-bold">{{ piece.ar }}</span>
                    <span class="truncate text-xs text-muted" dir="ltr">{{ piece.en }}</span>
                </button>
            </div>
            <p v-if="musicFailed" class="text-sm text-rose" role="alert">لم يُحفظ اختيارك. أعد تحميل الصفحة وحاول مجدداً.</p>
        </div>
    </section>
</template>
