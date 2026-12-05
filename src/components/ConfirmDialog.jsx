import { useEffect, useId, useRef, useState } from 'react';

const ConfirmDialog = ({
    open,
    title,
    description,
    confirmText = 'Confirmar',
    cancelText = 'Cancelar',
    variant = 'primary',
    isLoading = false,
    showCancel = true,
    showInput = false,
    inputType = 'text',
    inputLabel = '',
    inputPlaceholder = '',
    inputRequired = false,
    inputAutoComplete = 'off',
    defaultInputValue = '',
    onConfirm,
    onCancel,
}) => {
    const dialogRef = useRef(null);
    const inputRef = useRef(null);
    const [inputValue, setInputValue] = useState(defaultInputValue);
    const [inputError, setInputError] = useState('');
    const titleId = useId();
    const descId = useId();
    const inputId = useId();

    useEffect(() => {
        if (open) {
            setInputValue(defaultInputValue);
            setInputError('');
        }
    }, [open, defaultInputValue]);

    useEffect(() => {
        const dialog = dialogRef.current;
        if (!dialog) return;

        dialog.setAttribute('closedby', isLoading ? 'none' : 'any');

        if (open) {
            if (!dialog.open) {
                dialog.showModal();
            }
            if (showInput) {
                requestAnimationFrame(() => inputRef.current?.focus());
            }
        } else if (dialog.open) {
            dialog.close();
        }
    }, [open, showInput, isLoading]);

    const handleNativeCancel = (e) => {
        if (isLoading) {
            e.preventDefault();
            return;
        }
        e.preventDefault();
        onCancel?.();
    };

    const handleBackdropClick = (e) => {
        if (isLoading) return;
        if (e.target === dialogRef.current) {
            onCancel?.();
        }
    };

    const handleSubmit = (e) => {
        e.preventDefault();
        if (isLoading) return;
        if (showInput && inputRequired && !inputValue.trim()) {
            setInputError('Este campo es obligatorio.');
            inputRef.current?.focus();
            return;
        }
        onConfirm?.(showInput ? inputValue : undefined);
    };

    const accentBorderClass = variant === 'danger' ? 'border-t-4 border-t-[#a4262c]' : 'border-t-4 border-t-[#0078d4]';
    const confirmBtnClass = variant === 'danger'
        ? 'bg-[#a4262c] text-white hover:bg-[#8e1f25]'
        : 'bg-[#0078d4] text-white hover:bg-[#106ebe]';

    return (
        <dialog
            ref={dialogRef}
            onCancel={handleNativeCancel}
            onClick={handleBackdropClick}
            aria-labelledby={titleId}
            aria-describedby={description ? descId : undefined}
            className={`logix-native-dialog w-[min(440px,calc(100vw-32px))] rounded border border-[#d2d0ce] bg-white p-0 text-black font-['Segoe_UI',Tahoma,sans-serif] font-normal shadow-xl backdrop:bg-black/40 ${accentBorderClass}`}
        >
            <form onSubmit={handleSubmit} className="p-5 space-y-4">
                <div className="space-y-1.5">
                    <h2 id={titleId} className="text-[15px] font-normal text-black">
                        {title}
                    </h2>
                    {description && (
                        <p id={descId} className="text-[13px] leading-relaxed text-[#1f1f1f] font-normal whitespace-pre-line">
                            {description}
                        </p>
                    )}
                </div>

                {showInput && (
                    <div className="space-y-1">
                        {inputLabel && (
                            <label htmlFor={inputId} className="block text-[12px] font-normal text-black">
                                {inputLabel}
                            </label>
                        )}
                        <input
                            ref={inputRef}
                            id={inputId}
                            type={inputType}
                            value={inputValue}
                            onChange={(e) => {
                                setInputValue(e.target.value);
                                if (inputError) setInputError('');
                            }}
                            placeholder={inputPlaceholder}
                            autoComplete={inputAutoComplete}
                            required={inputRequired}
                            disabled={isLoading}
                            className="h-9 w-full rounded border border-[#8a8886] bg-white px-3 text-[13px] text-black font-normal focus:border-[#0078d4] focus:outline-none"
                        />
                        {inputError && (
                            <p role="alert" className="text-[12px] text-[#a4262c] font-normal">
                                {inputError}
                            </p>
                        )}
                    </div>
                )}

                <div className="flex flex-wrap justify-end gap-2 pt-2 border-t border-[#edebe9]">
                    {showCancel && (
                        <button
                            type="button"
                            onClick={() => onCancel?.()}
                            disabled={isLoading}
                            className="min-h-[34px] rounded border border-[#8a8886] bg-white px-4 py-1.5 text-[12px] font-normal text-black hover:bg-[#f3f3f3] disabled:opacity-50 cursor-pointer"
                        >
                            {cancelText}
                        </button>
                    )}
                    <button
                        type="submit"
                        disabled={isLoading}
                        className={`min-h-[34px] rounded px-4 py-1.5 text-[12px] font-normal transition-colors disabled:opacity-50 cursor-pointer ${confirmBtnClass}`}
                    >
                        {isLoading ? 'Procesando...' : confirmText}
                    </button>
                </div>
            </form>
        </dialog>
    );
};

export default ConfirmDialog;
