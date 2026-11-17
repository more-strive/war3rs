
void FUN_6f412990(int param_1,undefined4 param_2,int param_3)

{
  undefined2 uVar1;
  bool bVar2;
  int *piVar3;
  undefined4 uVar4;
  int iVar5;
  uint uVar6;
  uint uVar7;
  undefined4 uVar8;
  int *in_ECX;
  undefined4 uVar9;
  uint local_14;
  
  iVar5 = DAT_6fbe4238;
  piVar3 = (int *)in_ECX[0xc];
  if (piVar3 == (int *)0x0) {
    piVar3 = (int *)FUN_6f038ae0();
  }
  uVar4 = (**(code **)(*piVar3 + 0xec))();
  FUN_6f668890();
  uVar1 = *(undefined2 *)(iVar5 + 0x28);
  if (in_ECX[0x25] == 0) {
    iVar5 = (**(code **)(*in_ECX + 0x290))();
    bVar2 = true;
    if (iVar5 != 0) goto LAB_6f4129ff;
  }
  bVar2 = false;
LAB_6f4129ff:
  local_14 = 0;
  if (*(int *)(param_1 + 4) != 0) {
    do {
      uVar8 = *(undefined4 *)(*(int *)(param_1 + 8) + local_14 * 4);
      iVar5 = FUN_6f1cce70(uVar4,uVar1);
      if ((iVar5 != 0) && (iVar5 = (**(code **)(*in_ECX + 0x308))(uVar8), iVar5 != 0)) {
        uVar6 = FUN_6f6ac3c0();
        uVar7 = FUN_6f6ad2e0();
        if ((uVar6 < uVar7) && (iVar5 = FUN_6f248ab0(uVar8,2,1), iVar5 == 0)) {
          if (param_3 == 0) {
            iVar5 = 1;
          }
          else {
            iVar5 = (**(code **)(*in_ECX + 0x304))(uVar8);
          }
          if ((bVar2) && (iVar5 != 0)) {
            uVar9 = 1;
          }
          else {
            uVar9 = 0;
          }
          (**(code **)(*in_ECX + 0x294))(uVar8,param_2,0xd0142,0,uVar9,0,0,0,0,0xffffffff);
          FUN_6f6ac3c0();
          uVar8 = FUN_6f326ae0();
          FUN_6f358720(uVar8);
        }
      }
      local_14 = local_14 + 1;
    } while (local_14 < *(uint *)(param_1 + 4));
  }
  return;
}

