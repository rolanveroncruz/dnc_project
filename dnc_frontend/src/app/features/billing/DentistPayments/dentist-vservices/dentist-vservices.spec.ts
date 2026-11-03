import { ComponentFixture, TestBed } from '@angular/core/testing';

import { DentistVServices } from './dentist-vservices';

describe('DentistVServices', () => {
  let component: DentistVServices;
  let fixture: ComponentFixture<DentistVServices>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [DentistVServices]
    })
    .compileComponents();

    fixture = TestBed.createComponent(DentistVServices);
    component = fixture.componentInstance;
    fixture.detectChanges();
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });
});
