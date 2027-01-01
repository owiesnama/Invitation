import '../css/app.css';
import { createInertiaApp } from '@inertiajs/vue3';

void createInertiaApp({
    // The head is drawn on the server (`laravel::head`), so crawlers read it; this keeps it current on client-side visits.
    serverHead: true,
    progress: {
        color: '#20564a',
    },
});
