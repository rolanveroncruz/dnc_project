export interface TableColumn<T extends object = any> {
    key: string;       // The property name in your JSON (e.g., 'email')
    label: string;     // The text to display in the header (e.g., 'Email Address')
    sortable?: boolean; // Whether to allow sorting on this column
    widthPx?: number; // fixed width in pixels
    minWidthPx?: number; // minimum width in pixels
    maxWidthPx?: number; // maximum width in pixels
    cellTemplateKey?: TableCellTemplateKey; // e.g. 'chips', 'date', 'money', etc.
    actionButton?: TableActionButton<T>;
    checkbox?: TableCheckbox<T>;
    /**
     * When true, clicking this column's cell emits the table's `cellClicked`
     * output (and still bubbles to `rowClicked`). Icons in 'check' / 'checkonly'
     * cells no longer swallow the click.
     */
    clickable?: boolean;
}

export interface FilterConfig {
    key: string;
    label: string;
    options?: string[]; // If omitted, we can auto-calculate unique values from data
}
export type TableCellTemplateKey =
    | 'default'
    | 'date'
    | 'datetime'
    | 'chips'
    | 'check'
    | 'checkonly'
    | 'checkbox'
    | 'unorderedListCell'
    | 'actions'
    | 'actionsSmallFonts';

export interface TableActionButton<T = any> {
    label: string | ((row:T)=>string);
    icon?: string| ((row:T)=>string);
    onClick: (row: T) => void;
    color?: 'primary' | 'accent' | 'warn';
    disabled?: (row: T) => boolean;
    hidden?: (row: T) => boolean;
    hiddenText?: string | ((row: T) => string);
}

export interface TableCheckbox<T = any> {
    checked: (row: T)=>boolean;
    onChange: (row: T, checked:boolean) => void;
    disabled: (row: T) => boolean;
}
