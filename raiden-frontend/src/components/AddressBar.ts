export class AddressBar {
    private input: HTMLInputElement;
    private button: HTMLButtonElement;
    private onSubmit: (value: string) => void;

    constructor(root: HTMLElement, onSubmit: (value: string) => void) {
        const input = root.querySelector('#address-input');
        const button = root.querySelector('.address-btn');
        if (!(input instanceof HTMLInputElement) || !(button instanceof HTMLButtonElement)) {
            throw new Error('AddressBar: missing input or button');
        }

        this.input = input;
        this.button = button;
        this.onSubmit = onSubmit;

        this.input.addEventListener('keydown', (event) => {
            if (event.key === 'Enter') {
                this.onSubmit(this.input.value.trim());
            }
        });

        this.button.addEventListener('click', () => {
            this.onSubmit(this.input.value.trim());
        });
    }

    setValue(value: string): void {
        this.input.value = value;
    }

    focus(): void {
        this.input.focus();
        this.input.select();
    }
}
