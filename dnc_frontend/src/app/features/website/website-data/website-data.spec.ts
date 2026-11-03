import { ComponentFixture, TestBed } from '@angular/core/testing';

import { WebsiteData } from './website-data';

describe('WebsiteData', () => {
  let component: WebsiteData;
  let fixture: ComponentFixture<WebsiteData>;

  beforeEach(async () => {
    await TestBed.configureTestingModule({
      imports: [WebsiteData]
    })
    .compileComponents();

    fixture = TestBed.createComponent(WebsiteData);
    component = fixture.componentInstance;
    fixture.detectChanges();
  });

  it('should create', () => {
    expect(component).toBeTruthy();
  });
});
