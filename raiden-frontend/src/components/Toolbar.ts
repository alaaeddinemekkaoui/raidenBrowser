export class Toolbar {
    private back: HTMLButtonElement;
    private forward: HTMLButtonElement;
    private reload: HTMLButtonElement;
    private home: HTMLButtonElement;

    constructor(
        root: HTMLElement,
        handlers: {
            onBack: () => void;
            onForward: () => void;
            onReload: () => void;
            onHome: () => void;
        }
    ) {
        const back = root.querySelector('#btn-back');
        const forward = root.querySelector('#btn-forward');
        const reload = root.querySelector('#btn-reload');
        const home = root.querySelector('#btn-home');

        if (!(back instanceof HTMLButtonElement)
            || !(forward instanceof HTMLButtonElement)
            || !(reload instanceof HTMLButtonElement)
            || !(home instanceof HTMLButtonElement)) {
            throw new Error('Toolbar: missing buttons');
        }

        this.back = back;
        this.forward = forward;
        this.reload = reload;
        this.home = home;

        this.back.addEventListener('click', handlers.onBack);
        this.forward.addEventListener('click', handlers.onForward);
        this.reload.addEventListener('click', handlers.onReload);
        this.home.addEventListener('click', handlers.onHome);
    }

    setNavState(canGoBack: boolean, canGoForward: boolean): void {
        this.back.disabled = !canGoBack;
        this.forward.disabled = !canGoForward;
    }
}
