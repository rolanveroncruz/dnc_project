import {Component, DestroyRef, inject, OnInit, signal} from '@angular/core';
import {
    VerificationService,
    ExtendedVerificationLookupResponse,
    ToothSurface, ToothServiceType
} from '../../../api_services/verification-service';
import {Router} from '@angular/router';
import {TableColumn} from '../../../components/generic-data-table-component/table-interfaces';
import {takeUntilDestroyed} from '@angular/core/rxjs-interop';
import {GenericDataTableComponent} from '../../../components/generic-data-table-component/generic-data-table-component';
import {MatButton} from '@angular/material/button';
import {MatCard, MatCardContent, MatCardHeader, MatCardSubtitle, MatCardTitle} from '@angular/material/card';
import {MatDialog} from '@angular/material/dialog';
import {SimpleConfirmDialogComponent} from '../../../components/simple-confirm-dialog-component/simple-confirm-dialog-component';
import {
    ApprovalDialogComponent,
    ApprovalDialogData,
    ApprovalDialogResult
} from './approval-dialog-component/approval-dialog-component';
import {
    UploadHighEndServiceFilesComponent,
    UploadHighEndServiceFilesDialogData,
    UploadHighEndServiceFilesDialogResult
} from './upload-high-end-service-files-component/upload-high-end-service-files-component';
import {
    EditVerifications,
    EditVerificationsDialogData,
    EditVerificationsDialogResult
} from './edit-verifications/edit-verifications';
import {forkJoin} from 'rxjs';

@Component({
  selector: 'app-verifications-component',
    standalone: true,
    imports: [
        GenericDataTableComponent,
        MatButton,
        MatCard,
        MatCardContent,
        MatCardHeader,
        MatCardSubtitle,
        MatCardTitle
    ],
  templateUrl: './verifications-component.html',
  styleUrl: './verifications-component.scss',
})
export class VerificationsComponent implements OnInit {
    private readonly router = inject(Router);
    private readonly dialog = inject(MatDialog);
    private readonly verificationService = inject(VerificationService);
    private readonly destroyRef = inject(DestroyRef);
    verifications = signal<ExtendedVerificationLookupResponse[]>([]);
    tooth_surfaces = signal<ToothSurface[]>([]);
    tooth_service_types= signal<ToothServiceType[]>([]);


    readonly columns: TableColumn<ExtendedVerificationLookupResponse>[] = [
        { key: 'verification_id', label: 'ID' },
        { key: 'date_created', label: 'Date', cellTemplateKey: 'date' },
        {key: 'endorsement_agreement_corp_number', label: 'Agmt/Corp Number'},
        { key: 'dentist_name', label: 'Dentist'},
        { key: 'dental_clinic_name', label: 'Clinic'},
        { key: 'member_account_number', label: 'Account No.'},
        { key: 'master_list_member_name', label: 'Member'},
        {key: 'dental_service_name', label: 'Service'},
         {key: 'tooth_id', label: 'Tooth'},
        {key: 'tooth_surface_names', label: 'Surface'},
        {key: 'status_name', label: 'Status'},
        {key: 'date_service_performed', label: 'Service Date', cellTemplateKey: 'date'},
        {key: 'approval_string', label: 'Treatment Details'},
        { key: 'actions', label:'Actions', sortable: false, cellTemplateKey: 'actionsSmallFonts',
            actionButton: {
                label: this.getRowLabel,
                icon: this.getRowIcon,
                color: 'primary',
                // hide the button if status_id==0 (Canceled)
                // or status_id==99 (Done) or status_id=999 (Expired)
                // row_status_id==21(Waiting for dentist approval),
                hidden: (row: ExtendedVerificationLookupResponse) => row.status_id == 0 || row.status_id == 99 || row.status_id == 999 || row.status_id == 21,
                onClick: function (row: ExtendedVerificationLookupResponse): void {
                    console.log("In onRowClicked(), row:", row);
                }
            },
        }
    ]
    getRowLabel(row: ExtendedVerificationLookupResponse): string {
        if (row.status_id==1) {
            return 'Approve';
        } else if (row.status_id==2) {
            return 'Upload X-Ray';
        }
        return 'Get AppCode';
    }

    getRowIcon(row: ExtendedVerificationLookupResponse): string {
        return row.status_id==1 ? 'check' : 'upload';
    }


    // if status_id==0 (Cancelled) or status_id==99 (Done) or status_id=999 (Expired), hide Cancel button.
    isSecondaryActionHidden(row: ExtendedVerificationLookupResponse): boolean {
        return row.status_id ===0 || row.status_id ===99 || row.status_id ===999 || row.status_id ===21;
    }

    ngOnInit(): void {
        this.loadVerifications();
        this.loadToothLookups();


    }

    loadVerifications(){
        this.verificationService.getVerifications()
            .pipe(takeUntilDestroyed(this.destroyRef))
            .subscribe({
                next:(res)=> {
                    console.log("In load(), res:", res);
                    this.verifications.set(res)
                    console.log("In load(), this.verifications:", this.verifications());
                },
                error:(err)=> console.log("In load(), failed to load verifications",err )
            })

    }
    loadToothLookups(){
            forkJoin({
                toothSurfaces: this.verificationService.getToothSurfaces(),
                toothServiceTypes: this.verificationService.getToothServiceType(),
    }).subscribe({
            next: ({ toothSurfaces, toothServiceTypes }) => {
                this.tooth_surfaces.set(toothSurfaces);
                this.tooth_service_types.set(toothServiceTypes);
            },
            error: (err) => {
                console.error('Failed to load tooth lookups', err);
                this.tooth_surfaces.set([]);
                this.tooth_service_types.set([]);
            },
        });
    }

    onNewVerification(){
        this.router.navigate(['main/csr/verifications/new']);
    }


    onCancelVerification(row: ExtendedVerificationLookupResponse){
        const memberName = row.master_list_member_name || `Member #${row.master_list_member_id}`;
        const serviceName = row.dental_service_name || `Service #${row.dental_service_id}`;

        this.dialog.open(SimpleConfirmDialogComponent, {
            width: '400px',
            data: {
                title: 'Cancel Verification',
                message: `Are you sure you want to cancel verification for ${memberName} for ${serviceName}?`,
                confirmButtonText: 'Cancel Verification',
                cancelButtonText: 'Keep Verification',
            }
        }).afterClosed().subscribe((confirmed:boolean) => {
            if (!confirmed){
                return;
            }
            this.verificationService.cancelVerification(row.verification_id).subscribe({
                next: () => {
                    console.log("In onCancelVerification(), cancelled verification for ", memberName, " for ", serviceName);
                    this.loadVerifications();
                },
                error: (err) => {
                    console.log("In onCancelVerification(), failed to cancel verification for ", memberName, " for ", serviceName, err);
                }
            });

        });


    }


    // region: Edit Verification
    // Clicking a row opens the Edit Verification dialog, but only for verifications whose
    // approval code was already released (status_id == 99, Done). The row's own buttons stop
    // the click from reaching here.
    onRowClicked(row: ExtendedVerificationLookupResponse): void {
        if (row.status_id !== 99) {
            return;
        }
        this.openEditVerificationDialog(row);
    }

    openEditVerificationDialog(row: ExtendedVerificationLookupResponse): void {
        const dialogData: EditVerificationsDialogData = {
            verification_id: row.verification_id,
            date_created: row.date_created,
            dentist_name: row.dentist_name,
            dental_clinic_name: row.dental_clinic_name,
            master_list_member_name: row.master_list_member_name,
            member_account_number: row.member_account_number,
            endorsement_agreement_corp_number: row.endorsement_agreement_corp_number,
            status_name: row.status_name,
            approval_code: row.approval_code,
            approved_by: row.approved_by,
            approval_date: row.approval_date,
            date_service_performed: row.date_service_performed,
            tooth_surface_names: row.tooth_surface_names,
            dental_service_id: row.dental_service_id,
            dental_service_is_high_end: row.dental_service_is_high_end,
            tooth_id: row.tooth_id,
        };

        this.dialog.open<
            EditVerifications,
            EditVerificationsDialogData,
            EditVerificationsDialogResult
        >(EditVerifications, {
            width: '600px',
            maxWidth: '95vw',
            maxHeight: '95vh',
            data: dialogData,
            disableClose: true,
        }).afterClosed().subscribe(result => {
            if (result?.saved) {
                this.loadVerifications();
            }
        });
    }
    // endregion: Edit Verification

    onClickActionButton(row:ExtendedVerificationLookupResponse){
        console.log('Clicked Action Button');

        if (row.status_id == 1 || row.status_id == 3){
            this.openApprovalCodeDialog(row);

        }else if (row.status_id == 2) {
            this.openUploadXRayFile(row);

        }
    }
    // region: Get Approval Code

    openApprovalCodeDialog(row:ExtendedVerificationLookupResponse): void {
        const dialogData: ApprovalDialogData = {
            verification_id: row.verification_id,
            date: row.date_created,
            dentist_id: row.dentist_id,
            dentist_name: row.dentist_name,
            dental_service_id: row.dental_service_id,
            dental_service_name: row.dental_service_name,
            dental_service_record_tooth: row.record_tooth,
            dental_service_record_surface: row.record_surface,
            master_list_member_id: row.master_list_member_id,
            master_list_member_name: row.master_list_member_name,
            service_availed_date: undefined,
            approval_code: null,
            tooth_surfaces: this.tooth_surfaces(),
            tooth_service_types: this.tooth_service_types(),
            approved_amount: row.approved_amount,
            dentist_notes: row.dentist_notes,
        }
        console.log("In openApprovalCodeDialog(), dialogData:", dialogData);

        const dialogRef = this.dialog.open<
            ApprovalDialogComponent,
            ApprovalDialogData,
            ApprovalDialogResult
        >(ApprovalDialogComponent, {
            width: '900px',
            maxWidth: '95vw',
            maxHeight: '95vh',
            panelClass: 'approval-dialog-panel',
            data: dialogData,
            disableClose: true,
        });
        dialogRef.afterClosed().subscribe(result => {
            if (!result?.confirmed) {
                this.loadVerifications();
                return;
            }
            this.loadVerifications();
        })
    }
    // endregion: Get Approval Code

    openUploadXRayFile(row:ExtendedVerificationLookupResponse): void{
        const dialogData: UploadHighEndServiceFilesDialogData = {
            verification_id: row.verification_id,
            date: row.date_created,
            dentist_id: row.dentist_id,
            dentist_name: row.dentist_name,
            dental_service_id: row.dental_service_id,
            dental_service_name: row.dental_service_name,
            master_list_member_id: row.master_list_member_id,
            master_list_member_name: row.master_list_member_name,
        }
        const dialogRef = this.dialog.open<
            UploadHighEndServiceFilesComponent,
            UploadHighEndServiceFilesDialogData,
            UploadHighEndServiceFilesDialogResult
        >(UploadHighEndServiceFilesComponent, {
            width: '600px',
            data: dialogData,
            disableClose: true,
        });
        dialogRef.afterClosed().subscribe(result => {
            if (!result?.confirmed) {
                this.loadVerifications();
                return;
            }
            this.loadVerifications();
        })

    }

}
