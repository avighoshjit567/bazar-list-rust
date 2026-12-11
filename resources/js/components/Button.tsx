import type { ButtonHTMLAttributes } from 'react';

export default function Button({ className = '', ...button }: ButtonHTMLAttributes<HTMLButtonElement>) {
    return (
        <button
            className={`h-12 rounded-xl bg-emerald-800 px-5 text-base font-semibold text-white outline-none focus-visible:ring-2 focus-visible:ring-emerald-700/40 active:bg-emerald-900 disabled:opacity-60 ${className}`}
            {...button}
        />
    );
}
