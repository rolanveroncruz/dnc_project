import {
    Component,
    OnChanges,
    SimpleChanges,
    ChangeDetectionStrategy,
    ChangeDetectorRef,
    DestroyRef,
    ElementRef,
    inject,
    OnInit, Output, EventEmitter,
} from '@angular/core';
import { CommonModule } from '@angular/common';
import { MatDialogModule, MatDialogRef, MAT_DIALOG_DATA } from '@angular/material/dialog';
import { MatButtonModule } from '@angular/material/button';
import { MatSnackBar } from '@angular/material/snack-bar';

import { GenericDataTableComponent } from '../generic-data-table-component/generic-data-table-component';
import { TableColumn } from '../generic-data-table-component/table-interfaces';
import { MatTabsModule } from '@angular/material/tabs';
import { MasterListsForEndorsementResponse,  MasterListMemberForEndorsementMemberResponse} from '../../api_services/endorsement-master-list-service-types';
import { EndorsementMasterListService } from '../../api_services/endorsement-master-list-service';

interface MasterListDialogData {
    data: MasterListsForEndorsementResponse;
}
interface MasterListDialogRow extends MasterListMemberForEndorsementMemberResponse {
    file_name: string |null;
    date_uploaded: string |null;
    account_number_last_name: string;
}

interface MasterListTabViewModel{
    master_list_id: number | null;
    file_name: string |null;
    date_uploaded: string |null;
    rows: MasterListDialogRow[];
}
export interface MasterListMemberActiveClickEvent {
    file_name: string;
    master_list_member_id: number;
    account_number: string;
    last_name: string;
    first_name: string;
    middle_name: string;
    is_active: boolean;
}
@Component({
    selector: 'app-master-list-dialog',
    standalone: true,
    imports: [
        CommonModule,
        MatDialogModule,
        MatButtonModule,
        MatTabsModule,
        GenericDataTableComponent,
    ],
    templateUrl: './master-list-dialog-component.html',
    styleUrls: ['./master-list-dialog-component.scss'],
    changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MasterListDialogComponent implements OnInit, OnChanges {
    private readonly dialogData = inject<MasterListDialogData | null>(MAT_DIALOG_DATA, { optional: true });
    protected data: MasterListsForEndorsementResponse | null = null;
    protected rowsByMasterList: MasterListTabViewModel[] = [];
    private readonly masterListService = inject(EndorsementMasterListService);
    private readonly snackBar = inject(MatSnackBar);
    private readonly cdr = inject(ChangeDetectorRef);
    private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
    private readonly destroyRef = inject(DestroyRef);

    /** Emitted after a member has been successfully made inactive. */
    @Output() isActiveClicked = new EventEmitter<MasterListMemberActiveClickEvent>();

    /** True when the most recent click inside a table landed in the Active column. */
    private lastClickWasActiveCell = false;
    /** Member ids with an in-flight update, to prevent double submits. */
    private readonly pendingMemberIds = new Set<number>();

    protected readonly columnDefs: TableColumn[] = [
        { key: 'account_number', label: 'Account Number', },
        {key: 'last_name', label: 'Last Name'},
        { key: 'first_name', label: 'First Name', },
        { key: 'middle_name', label: 'Middle Name', sortable: true, },
        { key: 'is_active', label: 'Active', sortable: true, cellTemplateKey: 'check', },
    ];

    protected readonly dialogRef =
        inject<MatDialogRef<MasterListDialogComponent> | null>(MatDialogRef, {
            optional: true,
        });

    constructor() {
        // Capture phase runs before the check icon's stopPropagation() and the
        // row's click handler, so we can tell which column was clicked.
        const host = this.host.nativeElement;
        const listener = (event: MouseEvent) => this.onTableClickCapture(event);
        host.addEventListener('click', listener, true);
        this.destroyRef.onDestroy(() => host.removeEventListener('click', listener, true));
    }

    ngOnInit(): void {
        if (this.dialogData?.data) {
            this.data = this.dialogData.data;
            this.rebuildRows();
        }
    }

    ngOnChanges(changes: SimpleChanges): void {
        if (changes['members']) {
            this.rebuildRows();

        }
    }
    private rebuildRows():void{
        const masterLists = this.data?.master_lists ?? [];

        this.rowsByMasterList = masterLists.map((ml) => ({
            master_list_id: ml.master_list_id,
            file_name: ml.file_name,
            date_uploaded: ml.date_uploaded,
            rows: ml.members.map((m) => ({
                ...m,
                file_name: ml.file_name,
                date_uploaded: ml.date_uploaded,
                account_number_last_name: `${m.account_number} - ${m.last_name}`,
            })),
        }));
    }

    protected close(): void {
        this.dialogRef?.close();
    }

    private onTableClickCapture(event: MouseEvent): void {
        const target = event.target as HTMLElement | null;
        const td = target?.closest('td');
        this.lastClickWasActiveCell = !!td?.classList.contains('mat-column-is_active');
    }

    protected onRowClicked(row: MasterListDialogRow, masterList: MasterListTabViewModel): void {
        if (!this.lastClickWasActiveCell) return;
        this.lastClickWasActiveCell = false;

        // Only deactivation is supported; already-inactive members are left alone.
        if (!row.is_active) return;
        if (this.pendingMemberIds.has(row.id)) return;

        const name = `${row.last_name}, ${row.first_name} ${row.middle_name}`.trim();
        if (!window.confirm(`Make ${name} (${row.account_number}) inactive?`)) return;

        this.pendingMemberIds.add(row.id);
        this.masterListService.setMasterListMemberActive(row.id, false).subscribe({
            next: (updated) => {
                this.pendingMemberIds.delete(row.id);
                this.applyActiveState(masterList, row.id, updated.is_active);
                this.isActiveClicked.emit({
                    file_name: row.file_name ?? '',
                    master_list_member_id: row.id,
                    account_number: row.account_number,
                    last_name: row.last_name,
                    first_name: row.first_name,
                    middle_name: row.middle_name,
                    is_active: updated.is_active,
                });
                this.snackBar.open(`${name} is now inactive.`, 'OK', { duration: 3000 });
            },
            error: () => {
                this.pendingMemberIds.delete(row.id);
                this.snackBar.open('Failed to make member inactive.', 'OK', { duration: 5000 });
            },
        });
    }

    /**
     * Replace the tab's rows array (the table only refreshes when the `data`
     * input reference changes) and keep the source data in sync.
     */
    private applyActiveState(masterList: MasterListTabViewModel, memberId: number, isActive: boolean): void {
        masterList.rows = masterList.rows.map((r) =>
            r.id === memberId ? { ...r, is_active: isActive } : r
        );

        const source = this.data?.master_lists.find((ml) => ml.master_list_id === masterList.master_list_id);
        const member = source?.members.find((m) => m.id === memberId);
        if (member) member.is_active = isActive;

        this.cdr.markForCheck();
    }
}
