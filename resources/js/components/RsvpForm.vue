<script setup lang="ts">
import { useForm } from '@inertiajs/vue3';
import { computed, inject, ref, watch } from 'vue';

import { OWN_RSVP, OWN_WISH_NAME, PREVIEWING, RSVPS_FULL } from '@/invitation/preview';
import type { Translation } from '@/invitation/translations';

/* The guest's answer to whether they will come, shared by every theme and coloured by its tokens like the wish form.
   The theme shows it only while RSVPs are open. */
const props = defineProps<{ t: Translation }>();

// The couple's preview shows the form as guests see it, but there is nowhere for it to send to.
const previewing = inject(PREVIEWING, false);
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

const answer = computed(() => {
    const own = ownRsvp.value;
    if (!own) return '';

    return own.attending ? props.t.rsvpComing(own.guests) : props.t.rsvpNotComing;
});

function choose(attending: boolean) {
    form.attending = attending;
    form.clearErrors('attending');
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
}

function submit() {
    if (previewing || form.processing) return;
    form.clearErrors();
    if (!form.name.trim() || form.attending === null) {
        feedback.value = 'incomplete';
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

            if (feedback.value === 'sent' || feedback.value === 'updated') editing.value = false;
        },
        onFinish: () => {
            if (feedback.value === 'none' && !form.hasErrors) feedback.value = 'failed';
        },
    };

    if (ownRsvp.value) form.patch('/rsvps/mine', options);
    else form.post('/rsvps', options);
}

const showForm = computed(() => !ownRsvp.value || editing.value);

const field =
    'w-full rounded-(--radius-field) border border-field bg-paper px-3 py-2.5 text-base text-ink outline-none focus-visible:border-gold focus-visible:ring-2 focus-visible:ring-gold-light';
const focus = 'focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gold';
const choice = `min-h-11 flex-1 cursor-pointer rounded-(--radius-button) border border-gold px-4 py-2.5 text-base font-medium ${focus}`;
const stepper = `grid size-11 flex-none cursor-pointer place-items-center rounded-(--radius-button) border border-gold text-xl text-gold disabled:cursor-not-allowed disabled:opacity-40 ${focus}`;
</script>

<template>
    <!-- A guest who answered may still change it; nobody else can answer once the invitation is full. -->
    <p v-if="rsvpsFull && !ownRsvp" class="rounded-(--radius-field) bg-gold-wash px-3 py-2.5 text-sm" data-testid="rsvps-full">
        {{ t.rsvpsFull }}
    </p>
    <div v-else-if="!showForm" class="grid gap-3" data-testid="own-rsvp">
        <p class="rounded-(--radius-field) px-3 py-2.5 text-sm" :class="ownRsvp?.attending ? 'bg-sage-wash' : 'bg-gold-wash'">
            {{ answer }}
        </p>
        <p v-if="message" class="text-sm text-muted" role="status" data-testid="rsvp-feedback">{{ message }}</p>
        <div class="flex justify-end">
            <button
                type="button"
                data-testid="change-rsvp"
                :class="`min-h-11 cursor-pointer rounded-(--radius-button) border border-gold px-5 py-2.5 text-sm font-medium text-gold ${focus}`"
                @click="edit"
            >
                {{ t.rsvpChange }}
            </button>
        </div>
    </div>
    <form v-else class="grid gap-4" novalidate @submit.prevent="submit">
        <p v-if="previewing" class="rounded-(--radius-field) bg-gold-wash px-3 py-2.5 text-sm" data-testid="rsvp-preview-only">
            {{ t.rsvpPreviewOnly }}
        </p>
        <fieldset class="contents" :disabled="previewing || form.processing">
            <label class="grid gap-1 text-[13px] text-muted" for="r-name">
                {{ t.yourName }}
                <input id="r-name" v-model="form.name" :class="field" name="name" maxlength="60" autocomplete="name" required />
            </label>

            <div class="flex flex-wrap gap-3" role="group" :aria-label="t.rsvp">
                <button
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
                <textarea id="r-note" v-model="form.note" :class="[field, 'min-h-20 resize-y']" name="note" maxlength="300"></textarea>
            </label>

            <div class="flex justify-end">
                <button
                    type="submit"
                    data-testid="send-rsvp"
                    :class="`min-h-11 cursor-pointer rounded-(--radius-button) border border-gold bg-gold px-5 py-2.5 text-sm font-medium text-card disabled:cursor-not-allowed disabled:opacity-50 ${focus}`"
                >
                    {{ ownRsvp ? t.rsvpSave : t.rsvpSend }}
                </button>
            </div>
        </fieldset>
        <p class="min-h-[1.4em] text-sm text-rose" role="status" data-testid="rsvp-feedback">{{ message }}</p>
    </form>
</template>
