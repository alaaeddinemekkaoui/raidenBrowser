export interface TabViewItem {
    id: number;
    title: string;
    isActive: boolean;
}

export class TabsView {
    private root: HTMLElement;
    private onSelect: (id: number) => void;
    private onClose: (id: number) => void;

    constructor(root: HTMLElement, onSelect: (id: number) => void, onClose: (id: number) => void) {
        this.root = root;
        this.onSelect = onSelect;
        this.onClose = onClose;
    }

    render(tabs: TabViewItem[]): void {
        this.root.innerHTML = '';

        tabs.forEach((tab) => {
            const tabEl = document.createElement('div');
            tabEl.className = `tab ${tab.isActive ? 'active' : ''}`;

            const title = document.createElement('span');
            title.className = 'tab-title';
            title.textContent = tab.title || 'New Tab';

            const close = document.createElement('button');
            close.className = 'tab-close';
            close.textContent = '×';
            close.addEventListener('click', (event) => {
                event.stopPropagation();
                this.onClose(tab.id);
            });

            tabEl.addEventListener('click', () => this.onSelect(tab.id));

            tabEl.appendChild(title);
            tabEl.appendChild(close);
            this.root.appendChild(tabEl);
        });
    }
}
