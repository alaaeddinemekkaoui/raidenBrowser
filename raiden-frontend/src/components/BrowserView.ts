export class BrowserView {
    private frame: HTMLIFrameElement;

    constructor(root: HTMLElement) {
        const frame = root.querySelector('#webview');
        if (!(frame instanceof HTMLIFrameElement)) {
            throw new Error('BrowserView: missing iframe');
        }
        this.frame = frame;
    }

    setUrl(url: string): void {
        this.frame.src = url;
    }

    setVisible(visible: boolean): void {
        this.frame.style.display = visible ? 'block' : 'none';
    }

    reload(): void {
        this.frame.src = this.frame.src;
    }
}
