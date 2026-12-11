import '../css/app.css';
import { createInertiaApp, router, socketId } from '@inertiajs/react';
import { echo as liveTransport } from '@inertiajs/react/echo';
import { configureEcho, echo } from '@laravel/echo-react';

configureEcho({
    broadcaster: 'reverb',
    namespace: false,
});

// Lets the server skip the tab that made a change when it broadcasts that change...
socketId.resolveUsing(() => echo().socketId());

void createInertiaApp({
    serverHead: true,
    live: liveTransport(),
    progress: {
        color: '#047857',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
