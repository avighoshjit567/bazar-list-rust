import { router } from '@inertiajs/react';
import { useConnectionStatus } from '@laravel/echo-react';

/** Says so when the page has lost its live connection, because the list then stops updating by itself. */
export default function LiveStatus() {
    const status = useConnectionStatus();

    if (status === 'connected' || status === 'connecting') {
        return null;
    }

    return (
        <div
            role="status"
            className="flex items-center justify-between gap-3 bg-stone-800 px-5 py-2.5 text-sm text-white"
        >
            <p>Live updates are off. Other people's changes show after a reload.</p>
            <button
                type="button"
                onClick={() => router.reload()}
                className="shrink-0 rounded-lg border border-white/40 px-3 py-1.5 font-medium active:bg-white/10"
            >
                Reload
            </button>
        </div>
    );
}
