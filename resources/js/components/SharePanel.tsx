import { useEffect, useRef, useState } from 'react';

interface Props {
    listName: string;
    joinUrl: string;
    members: string[];
}

export default function SharePanel({ listName, joinUrl, members }: Props) {
    const linkInput = useRef<HTMLInputElement>(null);
    const [copied, setCopied] = useState(false);
    const canShare = typeof navigator !== 'undefined' && typeof navigator.share === 'function';

    useEffect(() => {
        if (!copied) {
            return;
        }

        const timer = window.setTimeout(() => setCopied(false), 2000);

        return () => window.clearTimeout(timer);
    }, [copied]);

    async function copy() {
        try {
            await navigator.clipboard.writeText(joinUrl);
            setCopied(true);
        } catch {
            linkInput.current?.select();
        }
    }

    function share() {
        void navigator.share({ title: `Bazar List: ${listName}`, url: joinUrl }).catch(() => undefined);
    }

    return (
        <section aria-label="Share this list" className="flex flex-col gap-3 bg-emerald-950 px-5 py-4 text-white">
            <p className="text-sm text-emerald-100">
                Anyone who opens this link while logged in joins the list. Send it to your household.
            </p>
            <input
                ref={linkInput}
                readOnly
                value={joinUrl}
                aria-label="Share link"
                onFocus={(event) => event.target.select()}
                className="h-11 w-full rounded-lg border border-white/20 bg-white/10 px-3 text-sm outline-none focus:border-white/60"
            />
            <div className="flex gap-2">
                <button
                    type="button"
                    onClick={() => void copy()}
                    className="h-11 grow rounded-lg bg-white px-4 text-sm font-semibold text-emerald-950 active:bg-emerald-100"
                >
                    {copied ? 'Copied' : 'Copy link'}
                </button>
                {canShare && (
                    <button
                        type="button"
                        onClick={share}
                        className="h-11 grow rounded-lg border border-white/30 px-4 text-sm font-semibold active:bg-white/10"
                    >
                        Share…
                    </button>
                )}
            </div>
            <p className="text-sm text-emerald-100">
                <span className="font-medium text-white">
                    {members.length === 1 ? '1 member' : `${members.length} members`}:
                </span>{' '}
                {members.join(', ')}
            </p>
        </section>
    );
}
