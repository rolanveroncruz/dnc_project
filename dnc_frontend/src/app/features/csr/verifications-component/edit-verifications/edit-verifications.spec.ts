import {provideZonelessChangeDetection} from '@angular/core';
import {ComponentFixture, TestBed} from '@angular/core/testing';
import {provideHttpClient} from '@angular/common/http';
import {HttpTestingController, provideHttpClientTesting} from '@angular/common/http/testing';
import {MAT_DIALOG_DATA, MatDialogRef} from '@angular/material/dialog';


import {EditVerifications, EditVerificationsDialogData} from './edit-verifications';
import {VerificationDentalService} from '../../../../api_services/verification-service';

const SERVICES: VerificationDentalService[] = [
    {id: 3, name: 'Extraction', type_id: 1, is_high_end: false, record_tooth: true, record_surface: false},
    {id: 5, name: 'Checkup', type_id: 1, is_high_end: false, record_tooth: false, record_surface: false},
    {id: 9, name: 'Crown', type_id: 3, is_high_end: true, record_tooth: true, record_surface: false},
];

const DIALOG_DATA: EditVerificationsDialogData = {
    verification_id: 42,
    date_created: '2026-02-01T00:00:00Z',
    dentist_name: 'Dr. Test',
    dental_clinic_name: 'Test Clinic',
    master_list_member_name: 'Member, Test',
    member_account_number: 'A-1',
    endorsement_agreement_corp_number: null,
    status_name: 'Done',
    approval_code: 'ABC-DEF-GHJ',
    approved_by: 'csr@test',
    approval_date: '2026-02-02T00:00:00Z',
    date_service_performed: '2026-02-01',
    tooth_surface_names: null,
    dental_service_id: 3,
    dental_service_is_high_end: false,
    tooth_id: '11',
};

describe('EditVerifications', () => {
    let component: EditVerifications;
    let fixture: ComponentFixture<EditVerifications>;
    let http: HttpTestingController;
    const dialogRef = {close: jasmine.createSpy('close')};

    beforeEach(async () => {
        dialogRef.close.calls.reset();
        await TestBed.configureTestingModule({
            imports: [EditVerifications],
            providers: [
                provideZonelessChangeDetection(),
                provideHttpClient(),
                provideHttpClientTesting(),
                {provide: MatDialogRef, useValue: dialogRef},
                {provide: MAT_DIALOG_DATA, useValue: DIALOG_DATA},
            ],
        }).compileComponents();

        http = TestBed.inject(HttpTestingController);
        fixture = TestBed.createComponent(EditVerifications);
        component = fixture.componentInstance;
        fixture.detectChanges();
        http.expectOne(req => req.url.endsWith('/verification_dental_services')).flush(SERVICES);
        await fixture.whenStable();
    });

    it('should create', () => {
        expect(component).toBeTruthy();
    });

    it('only offers procedures of the same kind (regular vs high-end)', () => {
        expect(component.services().map(s => s.id)).toEqual([3, 5]);
    });

    it('is not saveable until something changes', () => {
        expect(component.canSave()).toBeFalse();
        component.form.controls.tooth_id.setValue('12');
        expect(component.canSave()).toBeTrue();
    });

    it('clears the tooth and hides the field for a procedure without a tooth', () => {
        component.form.controls.dental_service_id.setValue(5);
        expect(component.showTooth()).toBeFalse();
        expect(component.form.controls.tooth_id.value).toBeNull();
        expect(component.canSave()).toBeTrue();
    });

    it('requires a tooth when the procedure records one', () => {
        component.form.controls.tooth_id.setValue(null);
        expect(component.form.controls.tooth_id.hasError('required')).toBeTrue();
        expect(component.canSave()).toBeFalse();
    });

    it('closes with saved=true when the server accepts the edit', () => {
        component.form.controls.tooth_id.setValue('12');
        component.save();
        const req = http.expectOne(r => r.url.endsWith('/verifications/42'));
        expect(req.request.method).toBe('PATCH');
        expect(req.request.body).toEqual({dental_service_id: 3, tooth_id: '12'});
        req.flush({reject_code: 0, reject_message: 'ok'});
        expect(dialogRef.close).toHaveBeenCalledWith({saved: true});
    });

    it('shows the rejection message and stays open when a rule rejects the edit', () => {
        component.form.controls.tooth_id.setValue('12');
        component.save();
        http.expectOne(r => r.url.endsWith('/verifications/42'))
            .flush({reject_code: 4, reject_message: 'conflict on this tooth'});
        expect(component.rejectMessage()).toBe('conflict on this tooth');
        expect(dialogRef.close).not.toHaveBeenCalled();
    });
});
