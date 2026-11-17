
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_6f36d870(int param_1)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  uint uVar4;
  int in_ECX;
  undefined4 uVar5;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 local_18;
  undefined4 uStack_14;
  undefined4 local_c;
  undefined4 local_8;
  
  FUN_6f34f3a0();
  piVar1 = (int *)FUN_6f0ca020(0);
  if (*(int *)(in_ECX + 0x2f8) != 0) {
    FUN_6f04f1a0();
  }
  *(undefined4 *)(in_ECX + 0x2f8) = 0;
  if (*(int *)(in_ECX + 0x300) != -1) {
    FUN_6f76eff0();
    *(undefined4 *)(in_ECX + 0x300) = 0xffffffff;
  }
  if (param_1 != 0) {
    local_18 = (undefined4)_DAT_6fbb9e04;
    local_c = local_18;
    uStack_14 = (undefined4)((ulonglong)_DAT_6fbb9e04 >> 0x20);
    local_8 = uStack_14;
    iVar2 = FUN_6f0bd460(&local_c);
    if (iVar2 != 0) {
      *(undefined4 *)(in_ECX + 0x2fc) = 1;
      (**(code **)(*piVar1 + 0xd0))();
    }
    uVar3 = FUN_6f1850d0();
    *(undefined4 *)(in_ECX + 0x2f8) = uVar3;
    uVar8 = 0;
    uVar4 = (uint)*(ushort *)(DAT_6fbe4238 + 0x28);
    uVar7 = 0;
    uVar6 = 0;
    uVar5 = 0;
    uVar3 = FUN_6f6a7700(0,0,0,uVar4,0);
    FUN_6f33def0(uVar3,uVar5,uVar6,uVar7,uVar4,uVar8);
    FUN_6f186f80(1);
    FUN_6f186590(1,0);
    return;
  }
  (**(code **)(*piVar1 + 0xd4))();
  return;
}

