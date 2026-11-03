import { ComponentFixture, TestBed } from '@angular/core/testing';

import { EditVerificationDialog } from './edit-verification-dialog';

describe('EditVerificationDialog', () => {
  let component: EditVerificationDialog;
  let fixture: ComponentFixture<EditVerificationDialog>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [EditVerificationDialog]
    })
    .compileComponents();

    fixture = TestBed.createComponent(EditVerificationDialog);
    component = fixture.componentInstance;
    fixture.detectChanges();
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });
});
