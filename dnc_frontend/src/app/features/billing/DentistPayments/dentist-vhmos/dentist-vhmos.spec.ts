import { ComponentFixture, TestBed } from '@angular/core/testing';

import { DentistVHMOs } from './dentist-vhmos';

describe('DentistVHMOs', () => {
  let component: DentistVHMOs;
  let fixture: ComponentFixture<DentistVHMOs>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [DentistVHMOs]
    })
    .compileComponents();

    fixture = TestBed.createComponent(DentistVHMOs);
    component = fixture.componentInstance;
    fixture.detectChanges();
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });
});
