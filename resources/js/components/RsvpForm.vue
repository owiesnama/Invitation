<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, inject, nextTick, ref, watch } from 'vue';

import { DEMO, OWN_RSVP, OWN_WISH_NAME, PREVIEWING, RSVPS_FULL, RSVPS_OPEN } from '@/invitation/preview';
import type { Translation } from '@/invitation/translations';

/* The guest's answer to whether they will come, shared by every theme and coloured by its tokens like the wish form.
   The theme shows it once RSVPs are open; if they close while the page is open, it says so in the form's place. */
const props = defineProps<{ t: Translation }>();

// The couple's preview shows the form as guests see it, but there is nowhere for it to send to.
const previewing = inject(PREVIEWING, false);
// A theme's demo on the marketing site sends nothing either, and says so in its own words.
const demo = inject(DEMO, false);
const rsvpsOpen = inject(RSVPS_OPEN, ref(true));
const rsvpsFull = inject(RSVPS_FULL, ref(false));
const ownRsvp = inject(OWN_RSVP, ref(null));
const ownWishName = inject(OWN_WISH_NAME, ref(null));

const MOST = 10;

const form = useForm({
    name: ownRsvp.value?.name ?? ownWishName.value ?? '',
    attending: (ownRsvp.value?.attending ?? null) as boolean | null,
    guests: ownRsvp.value?.guests || 1,
    note: ownRsvp.value?.note ?? '',
    // Where the server's answer-wide errors arrive; never sent.
    rsvp: null,
});

// A guest who sends a wish first finds their name already in the answer.
watch(ownWishName, (name) => {
    if (name && !form.name.trim()) form.name = name;
});

const editing = ref(false);

type Feedback = 'none' | 'incomplete' | 'sent' | 'updated' | 'expired' | 'failed';
const feedback = ref<Feedback>('none');

const nameInput = ref<HTMLInputElement | null>(null);
const attendButton = ref<HTMLButtonElement | null>(null);
const noteInput = ref<HTMLTextAreaElement | null>(null);
const changeButton = ref<HTMLButtonElement | null>(null);

const nameMissing = computed(() => !!form.errors.name || (feedback.value === 'incomplete' && !form.name.trim()));
const answerMissing = computed(
    () => !!form.errors.attending || !!form.errors.guests || (feedback.value === 'incomplete' && form.attending === null),
);
const noteInvalid = computed(() => !!form.errors.note);

const message = computed(() => {
    if (form.processing) return props.t.sending;
    if (form.errors.rsvp === 'full') return props.t.rsvpsFull;
    if (form.errors.rsvp === 'closed') return props.t.rsvpsClosed;
    if (form.errors.rsvp === 'throttled') return props.t.tooMany;
    if (form.errors.rsvp === 'already_sent') return props.t.rsvpAlreadySent;
    if (form.errors.rsvp === 'not_editable') return props.t.rsvpNotEditable;
    if (form.hasErrors || feedback.value === 'incomplete') return props.t.rsvpIncomplete;
    if (feedback.value === 'sent') return props.t.rsvpSent;
    if (feedback.value === 'updated') return props.t.rsvpUpdated;
    if (feedback.value === 'expired') return props.t.expired;
    if (feedback.value === 'failed') return props.t.rsvpFailed;

    return '';
});

const confirmed = computed(() => !form.processing && (feedback.value === 'sent' || feedback.value === 'updated'));

const answer = computed(() => {
    const own = ownRsvp.value;
    if (!own) return '';

    return own.attending ? props.t.rsvpComing(own.guests) : props.t.rsvpNotComing;
});

function choose(attending: boolean) {
    form.attending = attending;
    form.clearErrors('attending', 'guests');
}

function step(by: number) {
    form.guests = Math.min(MOST, Math.max(1, form.guests + by));
}

function edit() {
    const own = ownRsvp.value;
    if (own) {
        form.name = own.name;
        form.attending = own.attending;
        form.guests = own.guests || 1;
        form.note = own.note ?? '';
    }
    form.clearErrors();
    feedback.value = 'none';
    editing.value = true;
    nextTick(() => nameInput.value?.focus());
}

function cancel() {
    form.clearErrors();
    feedback.value = 'none';
    editing.value = false;
    nextTick(() => changeButton.value?.focus());
}

function focusFirstInvalid() {
    nextTick(() => {
        if (nameMissing.value) nameInput.value?.focus();
        else if (answerMissing.value) attendButton.value?.focus();
        else if (noteInvalid.value) noteInput.value?.focus();
    });
}

function submit() {
    if (previewing || form.processing) return;
    form.clearErrors();
    if (!form.name.trim() || form.attending === null) {
        feedback.value = 'incomplete';
        focusFirstInvalid();
        return;
    }

    feedback.value = 'none';
    // A guest who can't come brings nobody, so the count left in the stepper isn't sent.
    form.transform((answer) => ({
        name: answer.name.trim(),
        attending: answer.attending,
        ...(answer.attending && { guests: answer.guests }),
        note: answer.note.trim(),
    }));

    const options = {
        preserveScroll: true,
        preserveState: true,
        // Only the server's own confirmation counts: an expired form also redirects back without errors...
        onSuccess: (page: { flash?: Record<string, unknown>; props: Record<string, unknown> }) => {
            if (page.flash?.rsvp === 'sent') feedback.value = 'sent';
            else if (page.flash?.rsvp === 'updated') feedback.value = 'updated';
            else if (page.props.status === 'expired') feedback.value = 'expired';

            if (feedback.value === 'sent' || feedback.value === 'updated') {
                editing.value = false;
                nextTick(() => changeButton.value?.focus());
            }
        },
        onError: focusFirstInvalid,
        onFinish: () => {
            if (feedback.value === 'none' && !form.hasErrors) feedback.value = 'failed';
        },
    };

    if (ownRsvp.value) form.patch('/rsvps/mine', options);
    else form.post('/rsvps', options);
}

const showForm = computed(() => !ownRsvp.value || editing.value);

const field =
    'w-full rounded-(--radius-field) border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light aria-invalid:border-rose';
const focus = 'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const disabled = 'disabled:cursor-not-allowed disabled:opacity-50';
const choice = `min-h-11 flex-1 cursor-pointer rounded-(--radius-button) border border-gold px-4 py-2.5 text-base font-medium ${focus} ${disabled}`;
const stepper = `grid size-11 flex-none cursor-pointer place-items-center rounded-(--radius-button) border border-gold text-xl text-gold disabled:cursor-not-allowed disabled:opacity-40 ${focus}`;
const secondary = `min-h-11 cursor-pointer rounded-(--radius-button) border border-gold px-5 py-2.5 text-sm font-medium text-gold ${focus} ${disabled}`;
</script>

<template>
    <div class="grid gap-3">
        <!-- Closed while the page was open: what the guest answered stays theirs to see, though it can no longer change. -->
        <div v-if="!rsvpsOpen" class="grid gap-3" data-testid="rsvps-closed">
            <p class="rounded-(--radius-field) bg-gold-wash px-3 py-2.5 text-sm">{{ t.rsvpsClosed }}</p>
            <p v-if="ownRsvp" class="text-sm text-muted" data-testid="own-rsvp">{{ answer }}</p>
        </div>
        <!-- A guest who answered may still change it; nobody else can answer once the invitation is full. -->
        <p v-else-if="rsvpsFull && !ownRsvp" class="rounded-(--radius-field) bg-gold-wash px-3 py-2.5 text-sm" data-testid="rsvps-full">
            {{ t.rsvpsFull }}
        </p>
        <div v-else-if="!showForm" class="grid gap-3" data-testid="own-rsvp">
            <p class="rounded-(--radius-field) px-3 py-2.5 text-sm" :class="ownRsvp?.attending ? 'bg-sage-wash' : 'bg-gold-wash'">
                {{ answer }}
            </p>
            <div class="flex justify-end">
                <button ref="changeButton" type="button" data-testid="change-rsvp" :class="secondary" @click="edit">
                    {{ t.rsvpChange }}
                </button>
            </div>
        </div>
        <form v-else class="grid gap-4" novalidate @submit.prevent="submit">
            <p v-if="previewing" class="rounded-(--radius-field) bg-gold-wash px-3 py-2.5 text-sm" data-testid="rsvp-preview-only">
                {{ demo ? t.rsvpDemoOnly : t.rsvpPreviewOnly }}
            </p>
            <fieldset class="contents" :disabled="previewing || form.processing">
                <label class="grid gap-1 text-[13px] text-muted" for="r-name">
                    {{ t.yourName }}
                    <input
                        id="r-name"
                        ref="nameInput"
                        v-model="form.name"
                        :class="field"
                        name="name"
                        maxlength="60"
                        autocomplete="name"
                        required
                        :aria-invalid="nameMissing || undefined"
                        :aria-describedby="nameMissing ? 'r-feedback' : undefined"
                    />
                </label>

                <div
                    class="flex flex-wrap gap-3"
                    role="group"
                    :aria-label="t.rsvp"
                    :aria-describedby="answerMissing ? 'r-feedback' : undefined"
                >
                    <button
                        ref="attendButton"
                        type="button"
                        data-testid="rsvp-attend"
                        :aria-pressed="form.attending === true"
                        :class="[choice, form.attending === true ? 'bg-gold text-card' : 'bg-transparent text-gold']"
                        @click="choose(true)"
                    >
                        {{ t.rsvpAttend }}
                    </button>
                    <button
                        type="button"
                        data-testid="rsvp-decline"
                        :aria-pressed="form.attending === false"
                        :class="[choice, form.attending === false ? 'bg-gold text-card' : 'bg-transparent text-gold']"
                        @click="choose(false)"
                    >
                        {{ t.rsvpDecline }}
                    </button>
                </div>

                <div v-if="form.attending" class="flex flex-wrap items-center justify-between gap-3">
                    <span id="r-guests" class="text-[13px] text-muted">{{ t.rsvpGuests }}</span>
                    <div class="flex items-center gap-3" role="group" aria-labelledby="r-guests">
                        <button type="button" :class="stepper" :aria-label="t.rsvpFewer" :disabled="form.guests <= 1" @click="step(-1)">−</button>
                        <output class="min-w-8 text-center text-xl text-ink tabular-nums" aria-live="polite" data-testid="rsvp-guests">
                            {{ t.count(form.guests) }}
                        </output>
                        <button type="button" :class="stepper" :aria-label="t.rsvpMore" :disabled="form.guests >= MOST" @click="step(1)">+</button>
                    </div>
                </div>

                <label class="grid gap-1 text-[13px] text-muted" for="r-note">
                    {{ t.rsvpNote }}
                    <textarea
                        id="r-note"
                        ref="noteInput"
                        v-model="form.note"
                        :class="[field, 'min-h-20 resize-y']"
                        name="note"
                        maxlength="300"
                        :aria-invalid="noteInvalid || undefined"
                        :aria-describedby="noteInvalid ? 'r-feedback' : undefined"
                    ></textarea>
                </label>

                <div class="flex flex-wrap justify-end gap-3">
                    <button v-if="ownRsvp" type="button" data-testid="cancel-rsvp" :class="secondary" @click="cancel">
                        {{ t.cancel }}
                    </button>
                    <button
                        type="submit"
                        data-testid="send-rsvp"
                        :class="`min-h-11 cursor-pointer rounded-(--radius-button) border border-gold bg-gold px-5 py-2.5 text-sm font-medium text-card ${focus} ${disabled}`"
                    >
                        {{ ownRsvp ? t.rsvpSave : t.rsvpSend }}
                    </button>
                </div>
            </fieldset>
        </form>
        <!-- One live region for every state, so a confirmation is announced even as the form gives way to the answer. -->
        <p
            id="r-feedback"
            class="min-h-[1.4em] text-sm"
            :class="confirmed ? 'text-muted' : 'text-rose'"
            role="status"
            data-testid="rsvp-feedback"
        >
            {{ rsvpsOpen ? message : '' }}
        </p>
    </div>
</template>
