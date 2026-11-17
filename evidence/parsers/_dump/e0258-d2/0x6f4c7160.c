
void FUN_6f4c7160(void)

{
  int iVar1;
  int in_ECX;
  undefined4 uVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined4 uVar10;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  if ((*(uint *)(in_ECX + 0x3c) & *(uint *)(in_ECX + 0x38)) != 0xffffffff) {
    iVar1 = FUN_6f044150();
    if (iVar1 != 0) {
      local_8 = *(undefined4 *)(in_ECX + 0x34);
      local_14 = 0;
      local_10 = 0;
      local_c = 0x3f800000;
      FUN_6f1a9320(local_8,&local_14,1);
      uVar2 = 0x3f800000;
      uVar3 = 0;
      uVar4 = 0;
      uVar5 = 0;
      uVar6 = 0x3f800000;
      uVar7 = 0;
      uVar8 = 0;
      uVar9 = 0;
      uVar10 = 0x3f800000;
      FUN_6f6a0ad0(0x3f800000,0,0,0,0x3f800000,0,0,0,0x3f800000);
      FUN_6f186ec0(uVar2,uVar3,uVar4,uVar5,uVar6,uVar7,uVar8,uVar9,uVar10);
    }
  }
  return;
}

