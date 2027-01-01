<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { computed, inject, ref } from 'vue';

import WishMedia from '@/components/WishMedia.vue';
import WishMediaPicker from '@/components/WishMediaPicker.vue';
import { DEMO, PREVIEWING, WISH_MEDIA, WISHES_FULL, WISHES_OPEN } from '@/invitation/preview';
import type { Translation } from '@/invitation/translations';
import type { ChosenMedia, MediaKind, OwnWish } from '@/types';

/* The guest's wish form, shared by every theme. It takes its colours, fonts and corner radius from the theme
   around it, through the tokens in app.css. */
const props = defineProps<{
    ownWish: OwnWish | null;
    t: Translation;
}>();

defineEmits<{ recording: [] }>();

// The couple's preview shows the form as guests see it, but there is nowhere for it to send to.
const previewing = inject(PREVIEWING, false);
// A theme's demo on the marketing site sends nothing either, and says so in its own words.
const demo = inject(DEMO, false);
const wishesOpen = inject(WISHES_OPEN, true);
const wishesFull = inject(WISHES_FULL, false);
const wishMedia = inject(WISH_MEDIA, ref<MediaKind[]>(['photo', 'audio', 'video']));

const form = useForm({
    name: props.ownWish?.name ?? '',
    message: props.ownWish?.message ?? '',
    wish: null,
    media: null,
    message_is_public: props.ownWish?.message_is_public ?? true,
    media_is_public: props.ownWish?.media_is_public ?? true,
});

const chosenMedia = ref<ChosenMedia | null>(null);

type Feedback = 'none' | 'incomplete' | 'sent' | 'updated' | 'expired' | 'failed';
const feedback = ref<Feedback>('none');

const formFeedback = computed(() => {
    if (form.processing && form.progress) return `${props.t.uploading} ${form.progress.percentage}%`;
    if (form.processing) return props.t.sending;
    if (form.errors.media === 'too_large') return props.t.mediaTooLarge;
    if (form.errors.media === 'unsupported') return props.t.mediaUnsupported;
    if (form.errors.media === 'package') return props.t.mediaNotIncluded;
    if (form.errors.media === 'unreadable') return props.t.mediaUnreadable;
    if (form.errors.media === 'busy') return props.t.mediaBusy;
    if (form.errors.media === 'too_many_pixels') return props.t.mediaTooManyPixels;
    if (form.errors.media === 'storage_full') return props.ownWish ? props.t.storageFullOnEdit : props.t.storageFull;
    if (form.errors.wish === 'full') return props.t.wishesFull;
    if (form.errors.wish === 'throttled') return props.t.tooMany;
    if (form.errors.wish === 'already_sent') return props.t.alreadySent;
    if (form.errors.wish === 'not_editable') return props.t.notEditable;
    // The window closed while the form was open.
    if (form.errors.wish === 'closed') return props.t.wishesClosed;
    if (form.hasErrors || feedback.value === 'incomplete') return props.t.needBoth;
    const saved = feedback.value === 'sent' || feedback.value === 'updated';
    if (saved && props.ownWish && !props.ownWish.message_is_public) return props.t.savedPrivately;
    if (feedback.value === 'sent') return props.t.sent;
    if (feedback.value === 'updated') return props.t.updated;
    if (feedback.value === 'expired') return props.t.expired;
    if (feedback.value === 'failed') return props.t.failed;

    return '';
});

const ownWishStatus = computed(() => {
    if (!props.ownWish) return '';
    if (!props.ownWish.message_is_public) return props.t.ownWishPrivate;
    if (props.ownWish.status === 'approved') return props.t.ownWishApproved;
    if (props.ownWish.status === 'rejected') return props.t.ownWishRejected;

    return props.t.ownWishPending;
});

const ownMediaStatus = computed(() => {
    const status = props.ownWish?.media?.status;
    if (!props.ownWish?.media_is_public) return props.t.ownMediaPrivate;
    if (status === 'approved') return props.t.ownMediaApproved;
    if (status === 'rejected') return props.t.ownMediaRejected;

    return props.t.ownMediaPending;
});

function removeOwnMedia() {
    if (previewing) return;
    router.delete('/wishes/mine/media', { preserveScroll: true, preserveState: true });
}

function submitWish() {
    if (previewing) return;
    form.clearErrors();
    if (!form.name.trim() || !form.message.trim()) {
        feedback.value = 'incomplete';
        return;
    }

    feedback.value = 'none';
    form.transform((wish) => ({
        name: wish.name.trim(),
        message: wish.message.trim(),
        message_is_public: wish.message_is_public,
        media_is_public: wish.media_is_public,
        ...(chosenMedia.value && { media_kind: chosenMedia.value.kind, media: chosenMedia.value.file }),
    }));

    if (props.ownWish) saveChanges();
    else sendWish();
}

function sendWish() {
    form.post('/wishes', confirmedByServer);
}

function saveChanges() {
    form.patch('/wishes/mine', confirmedByServer);
}

const confirmedByServer = {
    preserveScroll: true,
    preserveState: true,
    // Only the server's own confirmation counts: an expired form also redirects back without errors...
    onSuccess: (page: { flash?: Record<string, unknown>; props: Record<string, unknown> }) => {
        if (page.flash?.wish === 'sent') feedback.value = 'sent';
        else if (page.flash?.wish === 'updated') feedback.value = 'updated';
        else if (page.props.status === 'expired') feedback.value = 'expired';

        // Once saved, the wish shows the stored copy; an unsaved choice stays in the form to try again.
        if (feedback.value === 'sent' || feedback.value === 'updated') chosenMedia.value = null;
    },
    onFinish: () => {
        if (feedback.value === 'none' && !form.hasErrors) feedback.value = 'failed';
    },
};

const field =
    'w-full rounded-(--radius-field) border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light';
const choice = 'flex min-h-11 cursor-pointer items-center gap-2 text-sm text-ink';
</script>

<template>
    <div v-if="!wishesOpen" class="grid gap-3" data-testid="wishes-closed">
        <p class="rounded-(--radius-field) bg-gold-wash px-3 py-2.5 text-sm">{{ t.wishesClosed }}</p>
        <!-- What the guest sent stays theirs to see, though it can no longer change. -->
        <p v-if="ownWish" data-testid="own-wish" class="text-sm text-muted">{{ ownWishStatus }}</p>
    </div>
    <!-- A guest who sent one may still change it; nobody else can send another. -->
    <p v-else-if="wishesFull && !ownWish" class="rounded-(--radius-field) bg-gold-wash px-3 py-2.5 text-sm" data-testid="wishes-full">
        {{ t.wishesFull }}
    </p>
    <form v-else class="grid gap-3" novalidate @submit.prevent="submitWish">
        <p v-if="previewing" class="rounded-(--radius-field) bg-gold-wash px-3 py-2.5 text-sm" data-testid="preview-only">
            {{ demo ? t.demoOnly : t.previewOnly }}
        </p>
        <fieldset class="contents" :disabled="previewing">
        <label class="grid gap-1 text-[13px] text-muted" for="w-name">
            {{ t.yourName }}
            <input id="w-name" v-model="form.name" :class="field" name="name" maxlength="60" autocomplete="name" required />
        </label>
        <label class="grid gap-1 text-[13px] text-muted" for="w-msg">
            {{ t.yourWish }}
            <textarea
                id="w-msg"
                v-model="form.message"
                :class="[field, 'min-h-24 resize-y']"
                name="message"
                maxlength="600"
                required
            ></textarea>
        </label>
        <span class="text-xs text-muted tabular-nums" dir="ltr">{{ form.message.length }} / 600</span>

        <label :class="choice">
            <input v-model="form.message_is_public" type="checkbox" class="size-4 flex-none accent-gold" />
            {{ t.showMessage }}
        </label>

        <div v-if="ownWish?.media && !chosenMedia" class="grid gap-2" data-testid="own-media">
            <WishMedia :kind="ownWish.media.kind" :url="ownWish.media.url" :label="t.yourMedia" />
            <div class="flex flex-wrap items-center justify-between gap-2 text-[13px] text-muted">
                <span>{{ ownMediaStatus }}</span>
                <button
                    type="button"
                    class="min-h-11 cursor-pointer px-1 underline underline-offset-2"
                    :disabled="form.processing"
                    @click="removeOwnMedia"
                >
                    {{ t.removeMedia }}
                </button>
            </div>
        </div>
        <!-- Kept while a file is chosen, so a guest refused for storage can still drop it. -->
        <WishMediaPicker
            v-if="wishMedia.length > 0 || chosenMedia"
            v-model="chosenMedia"
            :t="t"
            :kinds="wishMedia"
            :disabled="form.processing"
            @recording="$emit('recording')"
        />

        <label v-if="chosenMedia || ownWish?.media" :class="choice">
            <input v-model="form.media_is_public" type="checkbox" class="size-4 flex-none accent-gold" />
            {{ t.showMedia }}
        </label>
        <p class="text-[13px] text-muted">{{ t.privateHint }}</p>

        <div class="flex justify-end">
            <button
                type="submit"
                data-testid="send-wish"
                :disabled="form.processing"
                class="min-h-11 cursor-pointer rounded-(--radius-button) border border-gold bg-gold px-5 py-2.5 text-sm font-medium text-card focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold disabled:cursor-not-allowed disabled:opacity-50"
            >
                {{ ownWish ? t.saveChanges : t.send }}
            </button>
        </div>
        </fieldset>
        <p class="min-h-[1.4em] text-sm text-rose" role="status" data-testid="wish-feedback">{{ formFeedback }}</p>
        <p
            v-if="ownWish"
            data-testid="own-wish"
            class="rounded-(--radius-field) px-3 py-2.5 text-sm"
            :class="ownWish.message_is_public && ownWish.status === 'approved' ? 'bg-sage-wash' : 'bg-gold-wash'"
        >
            {{ ownWishStatus }}
        </p>
    </form>
</template>
