import { usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';

/**
 * The app is mobile-only: every screen is one phone-width column.
 * On a wider display the same column sits centred on the page.
 */
export default function PhoneLayout({ children }: { children: ReactNode }) {
    const { flash } = usePage();
    const toast = typeof flash.toast === 'string' ? flash.toast : null;
    const [dismissed, setDismissed] = useState<unknown>(null);

    useEffect(() => {
        if (toast === null) {
            return;
        }

        const timer = window.setTimeout(() => setDismissed(flash), 5000);

        return () => window.clearTimeout(timer);
    }, [flash, toast]);

    return (
        <div className="min-h-dvh bg-stone-200">
            <div className="mx-auto flex min-h-dvh w-full max-w-[420px] flex-col bg-stone-50 text-stone-900 shadow-xl shadow-stone-900/10">
                {toast !== null && dismissed !== flash && (
                    <div
                        role="status"
                        className="flex items-center justify-between gap-3 bg-amber-100 py-1.5 pr-2 pl-5 text-sm font-medium text-amber-950 motion-safe:animate-arrive"
                    >
                        <p>{toast}</p>
                        <button
                            type="button"
                            aria-label="Dismiss message"
                            onClick={() => setDismissed(flash)}
                            className="flex size-9 shrink-0 items-center justify-center rounded-full text-lg active:bg-amber-200"
                        >
                            ×
                        </button>
                    </div>
                )}
                {children}
            </div>
        </div>
    );
}
