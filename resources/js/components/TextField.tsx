import type { InputHTMLAttributes, Ref } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
    ref?: Ref<HTMLInputElement>;
    wrapperClassName?: string;
}

export default function TextField({ label, name, error, wrapperClassName = '', ...input }: Props) {
    const errorId = `${name}-error`;

    return (
        <div className={`flex flex-col gap-1.5 ${wrapperClassName}`}>
            <label htmlFor={name} className="text-sm font-medium text-stone-700">
                {label}
            </label>
            <input
                id={name}
                name={name}
                aria-invalid={error ? true : undefined}
                aria-describedby={error ? errorId : undefined}
                className="h-12 w-full rounded-xl border border-stone-300 bg-white px-4 text-base text-stone-900 outline-none placeholder:text-stone-400 focus:border-emerald-700 focus:ring-2 focus:ring-emerald-700/20 aria-invalid:border-red-600"
                {...input}
            />
            {error && (
                <p id={errorId} className="text-sm text-red-700">
                    {error}
                </p>
            )}
        </div>
    );
}
