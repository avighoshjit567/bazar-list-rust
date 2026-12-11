import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

/**
 * The app is mobile-only: every screen is one phone-width column.
 * On a wider display the same column sits centred on the page.
 */
export default function PhoneLayout({ children }: { children: ReactNode }) {
    const { toast } = usePage().flash;

    return (
        <div className="min-h-dvh bg-stone-200">
            <div className="mx-auto flex min-h-dvh w-full max-w-[420px] flex-col bg-stone-50 text-stone-900 shadow-xl shadow-stone-900/10">
                {typeof toast === 'string' && (
                    <p role="status" className="bg-amber-100 px-5 py-3 text-sm font-medium text-amber-950">
                        {toast}
                    </p>
                )}
                {children}
            </div>
        </div>
    );
}
