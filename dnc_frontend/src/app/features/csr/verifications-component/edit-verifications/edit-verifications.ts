import {CommonModule} from '@angular/common';
import {ChangeDetectorRef, Component, computed, inject, Inject, OnInit, signal} from '@angular/core';
import {FormControl, FormGroup, ReactiveFormsModule, Validators} from '@angular/forms';
import {MAT_DIALOG_DATA, MatDialogModule, MatDialogRef} from '@angular/material/dialog';
import {MatButtonModule} from '@angular/material/button';
import {MatFormFieldModule} from '@angular/material/form-field';
import {MatSelectModule} from '@angular/material/select';
import {toSignal} from '@angular/core/rxjs-interop';
import {startWith} from 'rxjs';
import {
    VerificationDentalService,
    VerificationService,
} from '../../../../api_services/verification-service';

export interface EditVerificationsDialogData {
    verification_id: number;
    date_created: string | Date;
    dentist_name: string;
    dental_clinic_name: string;
    master_list_member_name: string;
    member_account_number: string;
    endorsement_agreement_corp_number: string | null;
    status_name: string;
    approval_code: string | null;
    approved_by: string | null;
    approval_date: string | Date | null;
    date_service_performed: string | Date | null;
    tooth_surface_names: string | null;
    dental_service_id: number;
    dental_service_is_high_end: boolean;
    tooth_id: string | null;
}

export interface EditVerificationsDialogResult {
    saved: boolean;
}

@Component({
    selector: 'app-edit-verifications',
    standalone: true,
    imports: [
        CommonModule,
        ReactiveFormsModule,
        MatDialogModule,
        MatButtonModule,
        MatFormFieldModule,
        MatSelectModule,
    ],
    templateUrl: './edit-verifications.html',
    styleUrl: './edit-verifications.scss',
})
export class EditVerifications implements OnInit {
    private readonly verificationService = inject(VerificationService);
    private readonly cdr = inject(ChangeDetectorRef);

    readonly toothIds: string[] = [
        '11', '12', '13', '14', '15', '16', '17', '18',
        '21', '22', '23', '24', '25', '26', '27', '28',
        '31', '32', '33', '34', '35', '36', '37', '38',
        '41', '42', '43', '44', '45', '46', '47', '48',
        '51', '52', '53', '54', '55',
        '61', '62', '63', '64', '65',
        '71', '72', '73', '74', '75',
        '81', '82', '83', '84', '85',
    ];

    readonly form = new FormGroup({
        dental_service_id: new FormControl<number | null>(null, {validators: [Validators.required]}),
        tooth_id: new FormControl<string | null>(null),
    });

    readonly loadingServices = signal(true);
    readonly loadError = signal<string | null>(null);
    readonly saving = signal(false);
    readonly rejectMessage = signal<string | null>(null);

    private readonly allServices = signal<VerificationDentalService[]>([]);

    // A high-end procedure can't be turned into a regular one, or the other way around, so only
    // procedures of the same kind as the current one are offered.
    readonly services = computed(() =>
        this.allServices().filter(s => s.is_high_end === this.data.dental_service_is_high_end)
    );

    private readonly selectedServiceId = toSignal(
        this.form.controls.dental_service_id.valueChanges.pipe(
            startWith(this.form.controls.dental_service_id.value)
        ),
        {initialValue: null as number | null}
    );

    readonly selectedService = computed(() =>
        this.allServices().find(s => s.id === this.selectedServiceId()) ?? null
    );

    // The tooth field is only shown when the selected procedure records a tooth.
    readonly showTooth = computed(() => this.selectedService()?.record_tooth ?? false);

    constructor(
        private dialogRef: MatDialogRef<EditVerifications, EditVerificationsDialogResult>,
        @Inject(MAT_DIALOG_DATA) public data: EditVerificationsDialogData,
    ) {
        this.form.controls.dental_service_id.setValue(this.data.dental_service_id);
        this.form.controls.tooth_id.setValue(this.data.tooth_id ?? null);

        this.form.controls.dental_service_id.valueChanges.subscribe(() => {
            this.rejectMessage.set(null);
            this.applyToothRequirement();
        });
        this.form.controls.tooth_id.valueChanges.subscribe(() => this.rejectMessage.set(null));
    }

    ngOnInit(): void {
        this.verificationService.getVerificationDentalServices().subscribe({
            next: (services) => {
                this.allServices.set(services);
                this.loadingServices.set(false);
                this.applyToothRequirement();
                this.cdr.detectChanges();
            },
            error: (err) => {
                console.error('Failed to load dental services', err);
                this.loadError.set('Failed to load the list of procedures. Please close and try again.');
                this.loadingServices.set(false);
                this.cdr.detectChanges();
            },
        });
    }

    // Requires a tooth only when the selected procedure records one. A procedure that doesn't
    // record a tooth has the tooth cleared, as the server does.
    private applyToothRequirement(): void {
        const tooth = this.form.controls.tooth_id;
        if (this.selectedService()?.record_tooth) {
            tooth.setValidators([Validators.required]);
        } else {
            tooth.clearValidators();
            if (this.selectedService()) {
                tooth.setValue(null, {emitEvent: false});
            }
        }
        tooth.updateValueAndValidity({emitEvent: false});
    }

    hasChanges(): boolean {
        const serviceId = this.form.controls.dental_service_id.value;
        const toothId = this.showTooth() ? (this.form.controls.tooth_id.value ?? null) : null;
        return serviceId !== this.data.dental_service_id || toothId !== (this.data.tooth_id ?? null);
    }

    canSave(): boolean {
        return this.form.valid && this.hasChanges() && !this.saving() && !this.loadingServices();
    }

    cancel(): void {
        this.dialogRef.close({saved: false});
    }

    save(): void {
        if (!this.canSave()) {
            this.form.markAllAsTouched();
            return;
        }
        const serviceId = this.form.controls.dental_service_id.value;
        if (serviceId == null) {
            return;
        }

        this.rejectMessage.set(null);
        this.saving.set(true);

        this.verificationService
            .editVerification(this.data.verification_id, {
                dental_service_id: serviceId,
                tooth_id: this.showTooth() ? (this.form.controls.tooth_id.value ?? null) : null,
            })
            .subscribe({
                next: (response) => {
                    this.saving.set(false);
                    if (response.reject_code === 0) {
                        this.dialogRef.close({saved: true});
                        return;
                    }
                    this.rejectMessage.set(response.reject_message || 'The edit was rejected.');
                    this.cdr.detectChanges();
                },
                error: (err) => {
                    console.error('Error editing verification:', err);
                    this.saving.set(false);
                    this.rejectMessage.set(
                        typeof err?.error === 'string' && err.error
                            ? err.error
                            : 'Error saving the changes. Please try again.'
                    );
                    this.cdr.detectChanges();
                },
            });
    }
}
